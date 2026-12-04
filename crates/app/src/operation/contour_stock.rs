//! Resolve declared stock and its mesh error for the world-free generation job.
//! Provenance: this project's stock definitions and recorded mesh-fidelity contract.

use flecs_ecs::prelude::World;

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
