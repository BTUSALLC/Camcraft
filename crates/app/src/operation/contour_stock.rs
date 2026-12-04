//! Resolve declared stock and its mesh error for the world-free generation job.
//! Provenance: this project's stock definitions and recorded mesh-fidelity contract.

use flecs_ecs::prelude::World;

use crate::geometry::{Point3, Triangle, cube, quat_rotate_point};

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
    let Some(exact_incoming) = exact_incoming_facets(world, setup, incoming.origin.as_deref())
    else {
        return (None, None);
    };
    let origin = allowance(world, incoming.origin.as_deref());
    let allowance = declared
        .zip(origin)
        .map(|(declared, origin)| declared.max(origin));
    let base = judged.map(<[Triangle]>::to_vec).or_else(|| {
        crate::model::find_by_name(world, &crate::setup::stock_entity_name(world, setup))
            .and_then(|e| crate::model::world_facets(world, &e))
    });
    let (lo, hi) = incoming.block;
    let facets = base.map(|mut facets| {
        facets.extend_from_slice(&cube(lo, hi).facets);
        facets.extend(exact_incoming);
        facets
    });
    match (facets, allowance) {
        (Some(facets), Some(allowance)) => (Some(facets), Some(allowance)),
        _ => (None, None),
    }
}

/// A simulation turn can round a near-quarter-turn to a lattice turn.
/// That rounded block is not a clearance proof. Read the original stock
/// and the two stored placements instead. Only exact signed-axis rotations
/// prove this cover; other accepted simulation turns give no dive proof.
fn exact_incoming_facets(
    world: &World,
    setup: Option<&str>,
    origin: Option<&str>,
) -> Option<Vec<Triangle>> {
    let origin = crate::setup::effective(world, origin)?;
    let setup = crate::setup::effective(world, setup)?;
    let from = crate::setup::def_of(world, &origin)?
        .part_alignment
        .unwrap_or_default();
    let to = crate::setup::def_of(world, &setup)?
        .part_alignment
        .unwrap_or_default();
    // Match geometry::geo2d's private COORD_LIMIT, also documented by
    // geometry::stock_cover::footprint, on the inputs too.
    // Each output below needs only a sign change and two additions; their
    // rounding stays below the existing cover's 0.01 mm outward pad.
    const COVER_COORD_LIMIT: f64 = 1e12;
    let bounded =
        |p: Point3| p.is_finite() && [p.x, p.y, p.z].iter().all(|v| v.abs() < COVER_COORD_LIMIT);
    if !bounded(from.pos) || !bounded(to.pos) {
        return None;
    }
    crate::setup_relative::transform_between(world, &origin, &setup).ok()?;
    let from_axes = exact_axes(from.rot)?;
    let to_axes = exact_axes(to.rot)?;
    let stock = crate::model::stock_world_aabb_for(world, Some(&origin))?;
    if !bounded(stock.min) || !bounded(stock.max) {
        return None;
    }
    let mut axes = [(0, 0.0); 3];
    for i in 0..3 {
        let source = from_axes
            .iter()
            .position(|(axis, _)| *axis == to_axes[i].0)?;
        axes[i] = (source, to_axes[i].1 * from_axes[source].1);
    }
    let source_pos = [from.pos.x, from.pos.y, from.pos.z];
    let target_pos = [to.pos.x, to.pos.y, to.pos.z];
    let map = |p: Point3| {
        let p = [p.x, p.y, p.z];
        let coord = |i: usize| axes[i].1 * (p[axes[i].0] - source_pos[axes[i].0]) + target_pos[i];
        let point = Point3::new(coord(0), coord(1), coord(2));
        bounded(point).then_some(point)
    };
    cube(stock.min, stock.max)
        .facets
        .into_iter()
        .map(|t| Some(Triangle::new(map(t.a)?, map(t.b)?, map(t.c)?)))
        .collect()
}

/// Read rotation coefficients without a translation or a tolerance snap.
fn exact_axes(rot: [f64; 4]) -> Option<[(usize, f64); 3]> {
    let x = quat_rotate_point(rot, Point3::new(1.0, 0.0, 0.0));
    let y = quat_rotate_point(rot, Point3::new(0.0, 1.0, 0.0));
    let z = quat_rotate_point(rot, Point3::new(0.0, 0.0, 1.0));
    let axis = |row: [f64; 3]| {
        if row.iter().any(|v| *v != -1.0 && *v != 0.0 && *v != 1.0)
            || row.iter().filter(|v| **v != 0.0).count() != 1
        {
            return None;
        }
        let i = row.iter().position(|v| *v != 0.0)?;
        Some((i, row[i]))
    };
    let axes = [
        axis([x.x, y.x, z.x])?,
        axis([x.y, y.y, z.y])?,
        axis([x.z, y.z, z.z])?,
    ];
    (axes[0].0 != axes[1].0 && axes[0].0 != axes[2].0 && axes[1].0 != axes[2].0).then_some(axes)
}
