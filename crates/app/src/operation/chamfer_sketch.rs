//! Closed placed DXF chains for 2D Chamfer (#4649).
//! Provenance: existing CamCraft sketch identity/placement and public chamfer-mill cone geometry.

use flecs_ecs::prelude::World;

use crate::cl::Toolpath;
use crate::geo2d::{Loop, Region};
use crate::machining2d::{self, ChamferParams, GenError, Side};

use super::contour_sketch::{SketchContourPlan, can_group_natural};
use super::contour_sketch_pick::collect_chains;
use super::{AreaCtx, FeatureSel, OpParams, SrcRef, apply_area_controls, stitch};

pub(crate) fn is_sketch_chamfer(world: &World, src: &SrcRef, params: &OpParams) -> bool {
    matches!(params, OpParams::Chamfer2D { .. })
        && (!crate::sketch_model::source_profiles(world, src).is_empty()
            // Typed sketch picks remain drawings when their profile is gone.
            // A failed source lookup cannot grant bevel credit to a cache.
            || matches!(src, SrcRef::Selection(items) if items.iter().any(|g|
                matches!(g.feature, FeatureSel::SketchChain(_) | FeatureSel::SketchLayer(_)))))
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
    let closed = plan.items.iter().collect::<Vec<_>>();
    if can_group_natural(&closed, cp.climb) {
        // Preserve the region's hole winding and the kernel's checks
        // against offset rides merging with neighboring selected loops.
        let mut path = machining2d::chamfer_with_tolerance(
            &region, &ChamferParams { inside: false, ..*cp }, tolerance,
        )?;
        path.notes.extend(plan.notes);
        return Ok((region, path));
    }

    let notes = plan.notes;
    let mut chains = Vec::with_capacity(plan.items.len());
    for item in plan.items {
        let raw = Region::new(vec![Loop::new(item.pts)?])?;
        let inside = item.eff_side == Some(Side::Inside);
        let mut local_area = area.clone();
        if let Some(ctx) = &mut local_area {
            ctx.contour_side(inside);
        }
        let region = apply_area_controls(raw, local_area.as_ref())?;
        chains.push(ChainRide { label: item.label, region, inside, climb: item.eff_climb });
    }
    check_neighbor_rides(&chains, cp.minimum_cone_radius)?;
    chains.sort_by(|a, b| b.region.area().abs().total_cmp(&a.region.area().abs()));
    let mut path = Toolpath::new(Vec::new());
    for chain in chains {
        let p = ChamferParams { inside: chain.inside, climb: chain.climb, ..*cp };
        let mut next = machining2d::chamfer_with_tolerance(&chain.region, &p, tolerance)
            .map_err(|error| error.after_moves(&path.moves))?;
        // stitch owns moves/cycles/compensation, not this planner's notes
        // or existing edge-break metadata. Preserve both for every loop.
        let breaks = std::mem::take(&mut next.breaks);
        let notes = std::mem::take(&mut next.notes);
        path = if path.moves.is_empty() { next } else { stitch(path, next) };
        path.breaks.extend(breaks);
        path.notes.extend(notes);
    }
    path.notes.extend(notes);
    Ok((region, path))
}

struct ChainRide {
    label: String,
    region: Region,
    inside: bool,
    climb: bool,
}

// Explicit sides and separate profiles cannot share an even-odd region:
// that would reinterpret an independently selected boss as a hole. Use
// the same offset geometry to retain their identities and reject rides
// whose swept offset bands overlap. The kernel still checks each ride's
// own loop count and surviving boundary spans.
fn check_neighbor_rides(chains: &[ChainRide], radius: f64) -> Result<(), GenError> {
    if radius == 0.0 || chains.len() < 2 {
        return Ok(());
    }
    let mut bands: Vec<Region> = Vec::with_capacity(chains.len());
    for (index, chain) in chains.iter().enumerate() {
        let shifted = chain.region.offset(if chain.inside { -radius } else { radius })?;
        let band = if chain.inside {
            chain.region.difference(&shifted)?
        } else {
            shifted.difference(&chain.region)?
        };
        for (other, previous) in bands.iter().enumerate() {
            if !band.intersect(previous)?.is_empty() {
                return Err(GenError::Invalid(format!(
                    "the tip offset of {radius} mm makes neighboring rides of {} and {} overlap; pick a smaller offset or select chains with more clearance",
                    chains[other].label, chains[index].label
                )));
            }
        }
        bands.push(band);
    }
    Ok(())
}
