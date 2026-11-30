//! The continuous half of the chamfer body check (#4735): each model facet
//! above the chamfer's top plane, cut into Z slabs, is held clear of the
//! tool's swept disc. A sloped wall can meet the tool between two sampled
//! heights; the facet test leaves no height unread.
//!
//! Provenance: polygon clipping by a plane (Sutherland and Hodgman, 1974)
//! and planar point and segment distances from computational-geometry
//! textbooks. No vendor material consulted.

use crate::geo2d::Point2;
use crate::geometry::{Point3, Triangle};

/// The most the cone's radius grows inside one slab (mm). Each slab is
/// read at the radius of its top, so a refusal comes at most this early.
/// A tool larger than `RADIUS_STEP * MAX_SLABS` (25.6 mm radius) uses
/// `MAX_SLABS` slabs, and its step is `radius / MAX_SLABS`. The check
/// stays conservative: it only refuses earlier.
const RADIUS_STEP: f64 = 0.05;
/// The most slabs that one cone uses.
const MAX_SLABS: usize = 512;
/// Areas (mm^2) and lengths below this are degenerate.
const TINY: f64 = 1e-12;

/// One slab of the tool above the top plane: its Z range and the largest
/// radius of the tool inside it.
#[derive(Clone, Copy, Debug)]
struct Slab {
    lo: f64,
    hi: f64,
    radius: f64,
}

/// The tool's slabs from `floor` up: thin slabs over the cone (its radius
/// grows `1 / slope` for each unit above `tip_z`), then one slab at the
/// full `radius` up to any height.
fn slabs(floor: f64, tip_z: f64, radius: f64, slope: f64) -> Vec<Slab> {
    let mut out = Vec::new();
    if !(floor.is_finite() && tip_z.is_finite() && radius.is_finite() && radius > 0.0) {
        return out;
    }
    let sat = if slope.is_finite() && slope > TINY { tip_z + radius * slope } else { f64::NEG_INFINITY };
    if sat > floor {
        let span = sat - floor;
        let want = (span / (RADIUS_STEP * slope)).ceil();
        let n = if want.is_finite() && want >= 1.0 { (want as usize).min(MAX_SLABS) } else { 1 };
        for k in 0..n {
            let lo = floor + span * k as f64 / n as f64;
            let hi = floor + span * (k + 1) as f64 / n as f64;
            out.push(Slab { lo, hi, radius: ((hi - tip_z) / slope).min(radius) });
        }
    }
    out.push(Slab { lo: floor.max(sat), hi: f64::INFINITY, radius });
    out
}

/// The first facet piece in `walls` that the tool meets along `ride`,
/// above `floor`, with its tip at `tip_z`. Each piece is a facet cut to one
/// slab; the tool's radius there is less than `graze` short of the slab's.
pub(super) fn first_hit(
    walls: &[Triangle],
    ride: &[Point2],
    floor: f64,
    tip_z: f64,
    radius: f64,
    slope: f64,
    graze: f64,
) -> Option<Point3> {
    let (lo, hi) = bounds(ride.iter().copied())?;
    let slabs = slabs(floor, tip_z, radius, slope);
    for t in walls {
        let zs = [t.a.z, t.b.z, t.c.z];
        let zmax = zs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let zmin = zs.iter().copied().fold(f64::INFINITY, f64::min);
        if !zmax.is_finite() || zmax <= floor {
            continue;
        }
        let Some((flo, fhi)) = bounds([t.a, t.b, t.c].iter().map(|p| Point2::new(p.x, p.y))) else {
            continue;
        };
        if flo.x > hi.x + radius || fhi.x < lo.x - radius || flo.y > hi.y + radius || fhi.y < lo.y - radius {
            continue;
        }
        for s in slabs.iter().filter(|s| s.lo <= zmax && s.hi >= zmin) {
            let r = s.radius - graze;
            if !r.is_finite() || r <= 0.0 {
                continue;
            }
            let piece = clip(&[t.a, t.b, t.c], s.lo, s.hi);
            let flat: Vec<Point2> = piece.iter().map(|p| Point2::new(p.x, p.y)).collect();
            if meets(ride, &flat, r) {
                let n = piece.len().max(1) as f64;
                let (x, y) = piece.iter().fold((0.0, 0.0), |(x, y), p| (x + p.x / n, y + p.y / n));
                let z = piece.iter().map(|p| p.z).fold(f64::INFINITY, f64::min);
                return Some(Point3::new(x, y, z));
            }
        }
    }
    None
}

fn bounds(points: impl Iterator<Item = Point2>) -> Option<(Point2, Point2)> {
    let mut out: Option<(Point2, Point2)> = None;
    for p in points {
        if !(p.x.is_finite() && p.y.is_finite()) {
            return None;
        }
        out = Some(match out {
            None => (p, p),
            Some((lo, hi)) => (Point2::new(lo.x.min(p.x), lo.y.min(p.y)), Point2::new(hi.x.max(p.x), hi.y.max(p.y))),
        });
    }
    out
}

/// The part of the convex polygon `poly` with `lo <= z <= hi`.
fn clip(poly: &[Point3], lo: f64, hi: f64) -> Vec<Point3> {
    let below = cut(poly, |p| p.z - lo);
    if hi.is_finite() { cut(&below, |p| hi - p.z) } else { below }
}

/// Sutherland-Hodgman against one plane: keeps the points where `side`
/// is not negative.
fn cut(poly: &[Point3], side: impl Fn(&Point3) -> f64) -> Vec<Point3> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    for (i, p) in poly.iter().enumerate() {
        let q = &poly[(i + 1) % poly.len()];
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            out.push(*p);
        }
        if (sp >= 0.0) != (sq >= 0.0) {
            let t = sp / (sp - sq);
            out.push(Point3::new(p.x + (q.x - p.x) * t, p.y + (q.y - p.y) * t, p.z + (q.z - p.z) * t));
        }
    }
    out
}

/// True when the convex polygon `poly` (a point or a segment when
/// degenerate) comes closer than `r` to the polyline `ride`.
fn meets(ride: &[Point2], poly: &[Point2], r: f64) -> bool {
    if poly.is_empty() || ride.is_empty() {
        return false;
    }
    if ride.iter().any(|p| inside(poly, *p)) {
        return true;
    }
    let ride_segs: Vec<(Point2, Point2)> =
        if ride.len() == 1 { vec![(ride[0], ride[0])] } else { ride.windows(2).map(|w| (w[0], w[1])).collect() };
    let n = poly.len();
    ride_segs.iter().any(|&(a, b)| (0..n).any(|i| seg_seg(a, b, poly[i], poly[(i + 1) % n]) < r))
}

fn cross(o: Point2, a: Point2, b: Point2) -> f64 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

/// `p` strictly inside a convex polygon with area.
fn inside(poly: &[Point2], p: Point2) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let area: f64 = (0..n).map(|i| cross(Point2::new(0.0, 0.0), poly[i], poly[(i + 1) % n])).sum();
    if area.abs() <= TINY {
        return false;
    }
    (0..n).all(|i| cross(poly[i], poly[(i + 1) % n], p) * area > 0.0)
}

fn point_seg(p: Point2, a: Point2, b: Point2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > TINY { (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    ((p.x - a.x - t * dx).powi(2) + (p.y - a.y - t * dy).powi(2)).sqrt()
}

/// The distance between segments `ab` and `cd` (either can be a point).
fn seg_seg(a: Point2, b: Point2, c: Point2, d: Point2) -> f64 {
    let (d1, d2) = (cross(c, d, a), cross(c, d, b));
    let (d3, d4) = (cross(a, b, c), cross(a, b, d));
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        return 0.0;
    }
    point_seg(a, c, d).min(point_seg(b, c, d)).min(point_seg(c, a, b)).min(point_seg(d, a, b))
}
