//! Resolve declared stock and its mesh error for the world-free generation job.
//! Provenance: this project's stock definitions and recorded mesh-fidelity contract.

use flecs_ecs::prelude::World;

use crate::geometry::{Triangle, cube};

/// No declared stock, or no proven mesh error, gives no clearance proof.
pub(super) fn allowance(world: &World, setup: Option<&str>) -> Option<f64> {
    let entity = crate::setup::stock_entity(world, setup)?;
    let shape = crate::model::stock_def_of(world, &entity)?;
    if let Some(chord) = camcraft_geometry::geometry::stock_cover::mesh_chord_error(&shape) {
        return Some(chord);
    }
    if !matches!(shape, crate::stock::StockShape::FromModel { .. })
        || !crate::model_fidelity::stock_fidelity_known(world, setup)
    {
        return None;
    }
    let name = crate::setup::stock_entity_name(world, setup);
    let chord = crate::model_fidelity::chord_behind(world, &name)
        .unwrap_or(crate::geometry::import::step::CHORD_CAP);
    (chord.is_finite() && chord >= 0.0 && !crate::model_fidelity::is_unknown(chord))
        .then_some(chord)
}

/// The dive cover of a setup entered with carried stock (#5438, third
/// review of #5461): the facets the cover hulls and its mesh allowance.
///
/// The facets are the stock the job judges (`judged`: the box that
/// replaces the declared stock, else the declared stock's own mesh) and
/// the uncut incoming block. The allowance is the larger mesh error of the
/// declared stock (`declared`) and of the origin setup's stock, because
/// each of the two is known by its mesh only. The cover then holds the
/// true incoming stock on every carried path, also where the declared box
/// holds the incoming MESH and nothing is substituted.
///
/// `None` facets (no declared mesh to read) or a `None` allowance (an
/// unknown mesh error on either side) give no cover: the dive is refused.
pub(super) fn carried_cover(
    world: &World,
    setup: Option<&str>,
    incoming: &super::carried_stock::Incoming,
    judged: Option<&[Triangle]>,
    declared: Option<f64>,
) -> (Option<Vec<Triangle>>, Option<f64>) {
    let origin = allowance(world, incoming.origin.as_deref());
    let allowance = declared.zip(origin).map(|(declared, origin)| declared.max(origin));
    let base = judged.map(<[Triangle]>::to_vec).or_else(|| {
        crate::model::find_by_name(world, &crate::setup::stock_entity_name(world, setup))
            .and_then(|e| crate::model::world_facets(world, &e))
    });
    let (lo, hi) = incoming.block;
    let facets = base.map(|mut facets| {
        facets.extend_from_slice(&cube(lo, hi).facets);
        facets
    });
    match (facets, allowance) {
        (Some(facets), Some(allowance)) => (Some(facets), Some(allowance)),
        _ => (None, None),
    }
}
