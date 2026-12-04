//! Conservative stock cover for plunge clearance.
//! Provenance: this project's stock-as-solid design; the existing Andrew hull and polygon offset APIs.

use crate::geo2d::{COORD_LIMIT, Loop, Point2, Region};

use super::Triangle;

/// Cover every stock facet in XY, including material between slice planes.
/// Only separate stock is transformed; the fallback material is already local.
/// An invalid or unrepresentable cover is `None`: callers must treat it as solid.
pub fn footprint(
    stock: Option<&[Triangle]>,
    material: &[Triangle],
    to_local: impl FnOnce(&[Triangle]) -> Vec<Triangle>,
) -> Option<Region> {
    if !finite(stock.unwrap_or(material)) {
        return None;
    }
    let local = stock.map(to_local);
    let facets = local.as_deref().unwrap_or(material);
    if !finite(facets) {
        return None;
    }
    let points: Vec<_> = facets
        .iter()
        .flat_map(|t| [t.a, t.b, t.c])
        .map(|p| Point2::new(p.x, p.y))
        .collect();
    let hull = Loop::convex_hull(&points).ok().flatten()?;
    // At the permitted 1e12 mm coordinate limit, f64 grid conversions can
    // move a vertex by less than 0.001 mm in total. A 0.01 mm outward pad
    // covers this rounding as well as the hull's nearest-grid snap.
    let cover = Region::new(vec![hull]).ok()?.offset_sharp(0.01).ok()?;
    if cover.is_empty()
        || cover
            .loops()
            .iter()
            .flat_map(|ring| ring.points())
            .any(|p| {
                !p.x.is_finite()
                    || !p.y.is_finite()
                    || p.x.abs() >= COORD_LIMIT
                    || p.y.abs() >= COORD_LIMIT
            })
    {
        return None;
    }
    Some(cover)
}

fn finite(facets: &[Triangle]) -> bool {
    facets
        .iter()
        .flat_map(|t| [t.a, t.b, t.c])
        .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
}
