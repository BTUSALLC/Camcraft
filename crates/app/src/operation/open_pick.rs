//! #5181: a picked pocket floor grown past its open edges. An edge of the
//! picked area where the part stands nowhere at or above the floor (the
//! mouth of a notch cut into the part's side) is air, not a wall: the
//! tool's centre may ride up to it, as on a whole model (#1749). The
//! area grows a strip of the cutting reach past each such edge; the
//! pocket region law then takes the part material out of it again, so
//! the strip only ever adds air. A pick with no wall at all (a part's
//! top face) is no pocket floor and stays as given, and so is an edge
//! with no part under it (an area that already reaches out into the
//! stock, such as an open band closed by the stock outline).
//!
//! Provenance: our own design, the #1749 open-side law read for a
//! picked floor; no vendor material consulted.

use super::*;

/// How far past an edge the probe reads the part (mm).
const PROBE: f64 = 0.05;
/// The probe plane stands this far under the floor (mm): part material
/// at or above it beyond an edge is a wall (or a shelf at floor level).
const PROBE_DZ: f64 = 1e-3;
/// The share of the probe the part may fill while the edge reads open:
/// tessellation noise along the edge, not material.
const OPEN_FILL: f64 = 0.01;
/// Edges shorter than this (mm) are not probed: they are closed.
const EDGE_MIN: f64 = 1e-3;

/// `loops` (the picked area, its outer rings) grown by `reach` past each
/// open edge, read against `part` at `floor` (the lowest cutting plane).
/// `None` when no edge is open, or when no edge is a wall: the caller
/// keeps its own byte-stable reading.
///
/// # Errors
/// A section of `part` that cannot be read, or a region that cannot be
/// built.
pub(super) fn grow_open_edges(loops: &[Loop], part: &[Triangle], floor: f64, reach: f64) -> Result<Option<Region>, GenError> {
    if !(reach.is_finite() && reach > 0.0 && floor.is_finite()) || part.is_empty() {
        return Ok(None);
    }
    let mut enclosed = Region::empty();
    for l in loops {
        enclosed = enclosed.union(&Region::new(vec![l.clone()])?)?;
    }
    let z = floor - PROBE_DZ;
    let (mut walls, mut strips) = (0usize, Vec::new());
    for l in enclosed.loops().iter().filter(|l| l.is_ccw()) {
        let p = l.points();
        for (i, a) in p.iter().enumerate() {
            let Some(b) = p.get((i + 1) % p.len()) else { continue };
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len = dx.hypot(dy);
            if !(len.is_finite() && len > EDGE_MIN) {
                walls += 1;
                continue;
            }
            // Counter-clockwise: the area is on the left, air on the right.
            let (ex, ey, nx, ny) = (dx / len, dy / len, dy / len, -dx / len);
            let t = (len * 0.25).min(PROBE);
            let at = |s: &Point2, k: f64, w: f64| Point2::new(s.x + ex * k + nx * w, s.y + ey * k + ny * w);
            let probe = Region::new(vec![Loop::new(vec![at(a, t, 0.0), at(b, -t, 0.0), at(b, -t, PROBE), at(a, t, PROBE)])?])?;
            let filled = super::area::standing_inside(&probe, part, z)?.area().abs();
            if filled > OPEN_FILL * probe.area().abs() {
                walls += 1;
                continue;
            }
            // Only the part's own floor edge is a mouth: the part stands
            // under the whole edge on the area's side. An edge out in the
            // stock (an open band closed by the stock outline, #1762) stays.
            let inner = Region::new(vec![Loop::new(vec![at(a, t, -PROBE), at(b, -t, -PROBE), at(b, -t, 0.0), at(a, t, 0.0)])?])?;
            let under = super::area::standing_inside(&inner, part, z)?.area().abs();
            if under < (1.0 - OPEN_FILL) * inner.area().abs() {
                continue;
            }
            strips.push(Loop::new(vec![*a, *b, at(b, 0.0, reach), at(a, 0.0, reach)])?);
        }
    }
    if walls == 0 || strips.is_empty() {
        return Ok(None);
    }
    for s in strips {
        enclosed = enclosed.union(&Region::new(vec![s])?)?;
    }
    Ok(Some(enclosed))
}

#[cfg(test)]
mod law {
    use super::*;
    use crate::geometry::{Point3, cube};

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Loop {
        let p = Point2::new;
        Loop::new(vec![p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)]).expect("loop")
    }

    #[test]
    fn a_pick_with_no_wall_or_no_open_edge_stays_as_given() {
        let block = cube(Point3::new(-10.0, -10.0, 0.0), Point3::new(10.0, 10.0, 5.0)).facets.to_vec();
        // The block's own top: every edge open, no wall.
        assert!(grow_open_edges(&[rect(-10.0, -10.0, 10.0, 10.0)], &block, 5.0, 1.5).expect("reads").is_none());
        // A ring inside the block at its top: every edge a wall.
        assert!(grow_open_edges(&[rect(-5.0, -5.0, 5.0, 5.0)], &block, 5.0, 1.5).expect("reads").is_none());
        // An area that reaches out past the part: no part under its far
        // edge, so that edge is no floor mouth (#1762's open band).
        assert!(grow_open_edges(&[rect(-2.0, 4.0, 2.0, 15.0)], &block, 5.0, 1.5).expect("reads").is_none());
        // No reach, no growth.
        assert!(grow_open_edges(&[rect(-5.0, -5.0, 5.0, 10.0)], &block, 5.0, 0.0).expect("reads").is_none());
    }

    #[test]
    fn only_the_open_edge_grows() {
        let block = cube(Point3::new(-10.0, -10.0, 0.0), Point3::new(10.0, 10.0, 5.0)).facets.to_vec();
        // A notch floor whose +Y edge is the block's own +Y side.
        let grown = grow_open_edges(&[rect(-2.0, 4.0, 2.0, 10.0)], &block, 5.0, 1.5).expect("reads").expect("grows");
        let b = grown.bounds().expect("bounds");
        assert!((b.0.x + 2.0).abs() < 1e-9 && (b.1.x - 2.0).abs() < 1e-9, "{b:?}");
        assert!((b.0.y - 4.0).abs() < 1e-9 && (b.1.y - 11.5).abs() < 1e-9, "{b:?}");
        assert!((grown.area().abs() - 4.0 * 7.5).abs() < 1e-6);
    }
}
