//! Closed placed DXF chains for 2D Chamfer (#4649).
//! Provenance: existing CamCraft sketch identity/placement and public chamfer-mill cone geometry.

use flecs_ecs::prelude::World;

use crate::cl::Toolpath;
use crate::geo2d::{Loop, Region};
use crate::machining2d::{self, ChamferParams, GenError, Side};

use super::contour_sketch::SketchContourPlan;
use super::contour_sketch_pick::collect_chains;
use super::{AreaCtx, OpParams, SrcRef, apply_area_controls, stitch};

pub(crate) fn is_sketch_chamfer(world: &World, src: &SrcRef, params: &OpParams) -> bool {
    matches!(params, OpParams::Chamfer2D { .. })
        && !crate::sketch_model::source_profiles(world, src).is_empty()
}

pub(super) fn resolve_plan(
    world: &World,
    src: &SrcRef,
    params: &OpParams,
) -> Result<SketchContourPlan, GenError> {
    let OpParams::Chamfer2D { tolerance, side, climb, .. } = params else {
        return Err(GenError::Invalid("not a 2D Chamfer operation".into()));
    };
    let items = collect_chains(world, src, *tolerance, *side, *climb, &[])?;
    let mut region_loops = Vec::with_capacity(items.len());
    let mut inside = 0usize;
    // Validate the entire selection before making any path: an open chain
    // must not disappear from a mixed profile's generated result.
    for item in &items {
        if !item.closed {
            return Err(GenError::Invalid(format!(
                "{} is an open sketch chain - 2D Chamfer needs closed chains; select closed chains only",
                item.label
            )));
        }
        let Some(side) = item.eff_side else {
            let why = item.auto_role_err.as_deref().unwrap_or("the chain has no unambiguous material side");
            return Err(GenError::Invalid(format!(
                "{}: {}",
                item.label,
                why.replace("set a per-chain side override", "set the operation's material side")
            )));
        };
        inside += usize::from(side == Side::Inside);
        region_loops.push(Loop::new(item.pts.clone())?);
    }
    let notes = vec![format!(
        "DXF sketch chamfer: {} outside, {inside} inside closed chains",
        items.len().saturating_sub(inside)
    )];
    Ok(SketchContourPlan { items, region_loops, notes })
}

pub(super) fn account(
    world: &World,
    src: &SrcRef,
    params: &OpParams,
) -> (Vec<String>, Option<String>, Option<bool>) {
    match resolve_plan(world, src, params) {
        Ok(plan) => {
            let first = plan.items.first().and_then(|item| item.eff_side);
            let inside = first.and_then(|side| {
                plan.items.iter().all(|item| item.eff_side == Some(side))
                    .then_some(side == Side::Inside)
            });
            (plan.notes, None, inside)
        }
        Err(error) => (Vec::new(), Some(error.to_string()), None),
    }
}

pub(super) fn generate_plan(
    plan: SketchContourPlan,
    cp: &ChamferParams,
    tolerance: f64,
    area: Option<AreaCtx>,
) -> Result<(Region, Toolpath), GenError> {
    let raw = plan.region()?.ok_or_else(|| GenError::Empty("no closed sketch chains to chamfer".into()))?;
    let region = apply_area_controls(raw, area.as_ref())?;
    let mut chains = plan.items.into_iter().map(|item| {
        Ok((Loop::new(item.pts)?, item.eff_side == Some(Side::Inside), item.eff_climb))
    }).collect::<Result<Vec<_>, GenError>>()?;
    // Match the closed planner's deterministic largest-loop-first order.
    chains.sort_by(|a, b| b.0.area().abs().total_cmp(&a.0.area().abs()));
    let mut path = Toolpath::new(Vec::new());
    for (boundary, inside, climb) in chains {
        let mut local_area = area.clone();
        if let Some(ctx) = &mut local_area {
            ctx.contour_side(inside);
        }
        let local = apply_area_controls(Region::new(vec![boundary])?, local_area.as_ref())?;
        let p = ChamferParams { inside, climb, ..*cp };
        let mut next = machining2d::chamfer_with_tolerance(&local, &p, tolerance)
            .map_err(|error| error.after_moves(&path.moves))?;
        // stitch owns moves/cycles/compensation, not this planner's notes
        // or existing edge-break metadata. Preserve both for every loop.
        let breaks = std::mem::take(&mut next.breaks);
        let notes = std::mem::take(&mut next.notes);
        path = if path.moves.is_empty() { next } else { stitch(path, next) };
        path.breaks.extend(breaks);
        path.notes.extend(notes);
    }
    path.notes.extend(plan.notes);
    Ok((region, path))
}
