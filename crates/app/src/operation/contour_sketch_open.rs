//! Open DXF contour side choices, resolved against the operation's document (#4717).
//! Provenance: existing CamCraft sketch identity and open-run cutter-radius offset law.

use flecs_ecs::prelude::World;

use crate::cl::Toolpath;
use crate::geo2d::Point2;
use crate::machining2d::{self, ContourParams, GenError, Side};
use crate::model;
use crate::schema::Operation;

use super::contour_sketch::{ResolvedSketchChain, resolve_plan, validate_plan};
use super::{ChainSide, OpParams, SrcRef};

pub(super) fn notes(items: &[ResolvedSketchChain], outside: usize, inside: usize, open: usize) -> Vec<String> {
    if outside + inside + open == 0 { return Vec::new() }
    let sided = items.iter().filter(|item| item.open_side.is_some()).count();
    let summary = if sided == 0 {
        format!("DXF sketch contour: {outside} outside, {inside} inside, {open} open centerline")
    } else {
        format!("DXF sketch contour: {outside} outside, {inside} inside, {} open centerline, {sided} sided open", open - sided)
    };
    vec![summary]
}

pub(super) fn side_refusal(world: &World, src: &SrcRef, params: &OpParams) -> Option<String> {
    if let Some(why) = override_refusal(world, src, params) { return Some(why) }
    let OpParams::Contour { side, .. } = params else { return None };
    if *side != Side::Inside || matches!(src, SrcRef::Selection(_))
        || !crate::sketch_model::source_profiles(world, src).is_empty()
    { return None }
    Some("Side 'Inside' needs picked rings: this source machines the whole model section, whose \
         hole walls are already cut from inside - switch Side to Auto, or pick the wall's edges".into())
}

/// Resolve override identity and kind at command doors as well as generation.
pub(super) fn override_refusal(world: &World, src: &SrcRef, params: &OpParams) -> Option<String> {
    let OpParams::Contour { chain_overrides, .. } = params else { return None };
    if chain_overrides.is_empty() { return None }
    for row in chain_overrides {
        let pick = super::GeoSel { entity: row.entity.clone(), feature: super::FeatureSel::SketchChain(row.chain) };
        let label = crate::pick::geo_label(world, &pick);
        let Some((_, sketch)) = crate::sketch::find(world, &row.entity) else {
            return Some(format!("{label}: the per-chain override needs a DXF profile"));
        };
        let Some(chain) = sketch.data.chains().find(row.chain) else {
            return Some(format!("{label}: the per-chain override no longer names a chain; re-pick it"));
        };
        if let Some(side) = row.side {
            let valid = match side {
                ChainSide::Inside | ChainSide::Outside => chain.is_closed(),
                ChainSide::Left | ChainSide::Right => !chain.is_closed(),
            };
            if !valid {
                return Some(format!("{label} is {} sketch chain - {} side needs {} sketch chain",
                    if chain.is_closed() { "a closed" } else { "an open" }, side.word(),
                    if side.is_material_side() { "a closed" } else { "an open" }));
            }
        }
    }
    let mut selected = Vec::new();
    if let Err(error) = super::contour_sketch_pick::visit_src_chains(world, src, |entity, _, chain, _| {
        selected.push((entity.to_owned(), chain.id()));
        Ok(())
    }) { return Some(error.to_string()) }
    chain_overrides.iter().find(|row| !selected.contains(&(row.entity.clone(), row.chain)))
        .map(|row| format!("{}: per-chain override is not in this operation's selected chains", row.chain))
}

fn ride(item: &ResolvedSketchChain, distance: f64) -> Result<Vec<Point2>, GenError> {
    let Some(side) = item.open_side else { return Ok(item.pts.clone()) };
    let left = match side {
        ChainSide::Left => true,
        ChainSide::Right => false,
        ChainSide::Inside | ChainSide::Outside => return Err(GenError::Invalid(format!(
            "{}: {} needs a closed sketch chain", item.label, side.word()
        ))),
    };
    if !distance.is_finite() || distance <= 0.001 {
        return Err(GenError::Invalid(format!("{}: cutter radius plus wall stock must exceed 0.001 mm", item.label)));
    }
    let mut source = item.pts.clone();
    if item.reverse { source.reverse(); }
    let mut run = machining2d::offset_run_side(&source, distance, left)
        .map_err(|error| GenError::Invalid(format!("{}: {error}", item.label)))?
        .ok_or_else(|| GenError::Invalid(format!(
            "{}: the {} offset of {distance:.3} mm folds or vanishes; choose a smaller tool or a gentler chain",
            item.label, side.word()
        )))?;
    // The existing offset law leaves source material on the left. The
    // existing contour planner expects climb order, with material right.
    run.reverse();
    Ok(run)
}

pub(super) fn generate(
    item: &ResolvedSketchChain, params: &ContourParams, climb: bool,
    avoid: Option<&crate::verify::AvoidSpec>,
) -> Result<Toolpath, GenError> {
    let mut cp = params.clone();
    cp.side = Side::Auto;
    cp.climb = if item.open_side.is_some() { climb } else { item.eff_climb };
    if item.open_side.is_some() {
        if cp.tab_count > 0 {
            return Err(GenError::Invalid(format!("{}: tabs are not supported on a sided open sketch chain; clear the tabs", item.label)));
        }
        if !cp.picks.start.is_empty() {
            return Err(GenError::Invalid(format!("{}: the offset open sketch chain has no proved source start-point mapping; clear the start point", item.label)));
        }
        if !cp.picks.exit.is_empty() {
            return Err(GenError::Invalid(format!("{}: a sided open sketch chain leaves at its endpoint; clear the picked exit point", item.label)));
        }
    }
    let run = ride(item, cp.tool_diameter * 0.5 + cp.stock_to_leave)?;
    let path = match avoid {
        Some(spec) => machining2d::contour_along_chain_avoid(&run, &cp, spec),
        None => machining2d::contour_along_chain(&run, &cp),
    };
    let mut path = path.map_err(|error| {
        if item.open_side.is_some() {
            error.map_msg(|message| format!("{}: {message}", item.label))
        } else { error }
    })?;
    if let Some(side) = item.open_side {
        path.notes.push(format!("{}: {} of the authored chain after reversal, offset {:.3} mm (cutter radius plus wall stock)",
            item.label, side.word(), cp.tool_diameter * 0.5 + cp.stock_to_leave));
    }
    Ok(path)
}

pub(super) fn preview(world: &World, op: &Operation) -> Result<Vec<Vec<Point2>>, GenError> {
    let plan = resolve_plan(world, &op.src, &op.params)?;
    let comp = op.params.links().is_some_and(|links| links.approach.compensation.in_control());
    validate_plan(&plan, comp, "Control/Wear")?;
    let OpParams::Contour { stock_to_leave, .. } = &op.params else {
        return Err(GenError::Invalid("not a 2D Contour operation".into()));
    };
    if !plan.items.iter().any(|item| item.open_side.is_some()) { return Ok(plan.open_chains()) }
    let tool = model::find_by_name(world, &op.tool).and_then(|entity| model::tool_of(world, &entity))
        .ok_or_else(|| GenError::Invalid(format!("no tool named '{}'", op.tool)))?;
    plan.items.iter().filter(|item| !item.closed)
        .map(|item| ride(item, tool.diameter * 0.5 + stock_to_leave)).collect()
}
