//! Exact outside witnesses on the normalized sketch-Chamfer grid (#4649).
//! Provenance: integer orientation, even-odd ray parity and local corner cones;
//! the sign-only prototype; tests compare it with a separate rational oracle.

use crate::geo2d::{Point2, SCALE};
use super::{Kind, work};

pub(super) const GRID_LIMIT: i64 = 1i64 << 51;
type Checked<T> = Result<T, ()>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GridPoint { pub x: i64, pub y: i64 }

#[derive(Clone, Copy, Debug)]
pub(super) struct GridBox { pub min: GridPoint, pub max: GridPoint }

impl GridBox {
    pub fn edge(a: GridPoint, b: GridPoint) -> Self {
        Self { min: GridPoint { x: a.x.min(b.x), y: a.y.min(b.y) },
            max: GridPoint { x: a.x.max(b.x), y: a.y.max(b.y) } }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct GridEdge {
    pub a: GridPoint,
    pub b: GridPoint,
    pub prev: usize,
    pub ring: usize,
}

/// Inclusive conservative candidates; preparation validates each ring's winding.
/// `ray_query` includes all edges meeting y=p.y with max_x >= p.x.
pub(super) trait Boundary {
    fn edges(&self) -> &[GridEdge];
    fn rings(&self) -> &[Vec<GridPoint>];
    fn ring_ccw(&self, ring: usize) -> bool;
    fn query(&self, bounds: GridBox, out: &mut Vec<usize>);
    fn ray_query(&self, point: GridPoint, out: &mut Vec<usize>);
}

pub(super) fn grid(p: Point2) -> Checked<GridPoint> {
    work(Kind::Walk);
    let coordinate = |v: f64| {
        let q = (v * SCALE).round();
        if !v.is_finite() || !q.is_finite() || q.abs() > GRID_LIMIT as f64
            || ((q / SCALE) * SCALE).round() != q { return Err(()); }
        Ok(q as i64)
    };
    Ok(GridPoint { x: coordinate(p.x)?, y: coordinate(p.y)? })
}

fn valid(p: GridPoint) -> Checked<()> {
    if p.x.unsigned_abs() > GRID_LIMIT as u64 || p.y.unsigned_abs() > GRID_LIMIT as u64 {
        Err(())
    } else { Ok(()) }
}

type Vector = (i128, i128);
fn sub(a: GridPoint, b: GridPoint) -> Checked<Vector> {
    valid(a)?;
    valid(b)?;
    Ok((i128::from(a.x).checked_sub(i128::from(b.x)).ok_or(())?,
        i128::from(a.y).checked_sub(i128::from(b.y)).ok_or(())?))
}
fn cross(a: Vector, b: Vector) -> Checked<i128> {
    a.0.checked_mul(b.1).and_then(|x| b.0.checked_mul(a.1).and_then(|y| x.checked_sub(y))).ok_or(())
}
fn dot(a: Vector, b: Vector) -> Checked<i128> {
    a.0.checked_mul(b.0).and_then(|x| a.1.checked_mul(b.1).and_then(|y| x.checked_add(y))).ok_or(())
}
fn orient(a: GridPoint, b: GridPoint, p: GridPoint) -> Checked<i128> {
    cross(sub(b, a)?, sub(p, a)?)
}
fn on(p: GridPoint, a: GridPoint, b: GridPoint) -> Checked<bool> {
    Ok(orient(a, b, p)? == 0 && dot(sub(p, a)?, sub(p, b)?)? <= 0)
}

pub(super) fn winding(points: &[GridPoint]) -> Checked<bool> {
    let origin = *points.first().ok_or(())?;
    let mut area = 0i128;
    for (a, b) in points.iter().zip(points.iter().cycle().skip(1)).take(points.len()) {
        work(Kind::Exact);
        area = area.checked_add(cross(sub(*a, origin)?, sub(*b, origin)?)?).ok_or(())?;
    }
    if area == 0 { Err(()) } else { Ok(area > 0) }
}

pub(in crate::operation::chamfer_sketch) fn grid_winding(points: &[Point2]) -> Option<bool> {
    let points = points.iter().copied().map(grid).collect::<Checked<Vec<_>>>().ok()?;
    winding(&points).ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Location { Inside, Boundary, Outside }

struct Parity { inside: Vec<bool>, boundary: Vec<bool> }

fn parity(p: GridPoint, b: &impl Boundary) -> Checked<Parity> {
    valid(p)?;
    let mut result = Parity { inside: Vec::new(), boundary: Vec::new() };
    for _ in b.rings() {
        work(Kind::Pip);
        result.inside.push(false);
        result.boundary.push(false);
    }
    let mut candidates = Vec::new();
    b.ray_query(p, &mut candidates);
    for index in candidates {
        work(Kind::Pip);
        let edge = b.edges().get(index).ok_or(())?;
        if on(p, edge.a, edge.b)? {
            *result.boundary.get_mut(edge.ring).ok_or(())? = true;
        }
        if (edge.a.y > p.y) != (edge.b.y > p.y) {
            let side = orient(edge.a, edge.b, p)?;
            if (side > 0) == (edge.b.y > edge.a.y) {
                let flag = result.inside.get_mut(edge.ring).ok_or(())?;
                *flag = !*flag;
            }
        }
    }
    Ok(result)
}

pub(super) fn location(p: GridPoint, b: &impl Boundary) -> Checked<Location> {
    let parity = parity(p, b)?;
    let mut inside = false;
    for (on, ring_inside) in parity.boundary.iter().zip(&parity.inside) {
        work(Kind::Pip);
        if *on { return Ok(Location::Boundary); }
        inside ^= *ring_inside;
    }
    Ok(if inside { Location::Inside } else { Location::Outside })
}

// A bounded CCW interior runs counterclockwise from next to reversed previous.
// +1 is inside, 0 follows an edge, -1 is outside this local interior.
fn cone(next: Vector, previous: Vector, d: Vector) -> Checked<i8> {
    if next == (0, 0) || previous == (0, 0) || d == (0, 0) { return Err(()); }
    for edge in [next, previous] {
        if cross(edge, d)? == 0 && dot(edge, d)? > 0 { return Ok(0); }
    }
    let turn = cross(next, previous)?;
    let inside = if turn > 0 {
        cross(next, d)? > 0 && cross(d, previous)? > 0
    } else if turn < 0 {
        !(cross(previous, d)? >= 0 && cross(d, next)? >= 0)
    } else { cross(next, d)? > 0 };
    Ok(if inside { 1 } else { -1 })
}

fn leaves_outside(p: GridPoint, d: Vector, b: &impl Boundary) -> Checked<bool> {
    let state = parity(p, b)?;
    let mut corners = b.rings().iter().map(|_| {
        work(Kind::Pip);
        -2i8
    }).collect::<Vec<_>>();
    let mut candidates = Vec::new();
    b.query(GridBox::edge(p, p), &mut candidates);
    for index in candidates {
        work(Kind::Exact);
        let edge = b.edges().get(index).ok_or(())?;
        let directions = if edge.a == p {
            let previous = b.edges().get(edge.prev).ok_or(())?;
            Some((sub(edge.b, p)?, sub(previous.a, p)?))
        } else if edge.b != p && on(p, edge.a, edge.b)? {
            Some((sub(edge.b, p)?, sub(edge.a, p)?))
        } else { None };
        if let Some((mut next, mut previous)) = directions {
            if !b.ring_ccw(edge.ring) { std::mem::swap(&mut next, &mut previous); }
            let value = cone(next, previous, d)?;
            if value == 0 { return Ok(false); } // an actual departing boundary ray
            let result = corners.get_mut(edge.ring).ok_or(())?;
            *result = (*result).max(value); // union corners within one self-touching ring
        }
    }
    let mut inside = false;
    for (ring, on) in state.boundary.iter().copied().enumerate() {
        work(Kind::Pip);
        // Across distinct loops, holes and shells follow the Region's even-odd law.
        inside ^= if on {
            let value = corners[ring];
            if value == -2 { return Err(()); }
            value > 0
        } else { state.inside[ring] };
    }
    Ok(!inside)
}

fn opposite(a: i128, b: i128) -> bool { (a < 0 && b > 0) || (a > 0 && b < 0) }

/// One connected A ring at a time: callers must not join one ring's deep
/// witness to another ring's outside witness.
pub(super) fn strictly_outside(a: &[GridPoint], b: &impl Boundary) -> Checked<bool> {
    let first = *a.first().ok_or(())?;
    let mut state = location(first, b)?;
    if state == Location::Outside { return Ok(true); }
    let mut candidates = Vec::new();
    for (start, end) in a.iter().copied().zip(a.iter().copied().cycle().skip(1)).take(a.len()) {
        work(Kind::Walk);
        let d = sub(end, start)?;
        if d == (0, 0) { continue; }
        let back = sub(start, end)?;
        if state == Location::Boundary && leaves_outside(start, d, b)? { return Ok(true); }
        candidates.clear();
        b.query(GridBox::edge(start, end), &mut candidates);
        let mut touched = false;
        for &index in &candidates {
            work(Kind::Exact);
            let edge = b.edges().get(index).ok_or(())?;
            if opposite(orient(start, end, edge.a)?, orient(start, end, edge.b)?)
                && opposite(orient(edge.a, edge.b, start)?, orient(edge.a, edge.b, end)?) {
                return Ok(true);
            }
            touched |= on(start, edge.a, edge.b)? || on(end, edge.a, edge.b)?;
            if edge.a != start && edge.a != end && on(edge.a, start, end)? {
                touched = true;
                if leaves_outside(edge.a, d, b)? || leaves_outside(edge.a, back, b)? { return Ok(true); }
            }
        }
        // With no boundary event the entire stretch retains its classification.
        if touched { state = location(end, b)?; }
        if state == Location::Outside { return Ok(true); }
        if state == Location::Boundary && leaves_outside(end, back, b)? { return Ok(true); }
    }
    Ok(false)
}

#[cfg(test)]
#[path = "chamfer_pair_exact_tests.rs"]
mod tests;
