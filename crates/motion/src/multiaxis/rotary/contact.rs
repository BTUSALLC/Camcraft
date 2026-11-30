//! Where a ball touches the model (#4686): the model point nearest a
//! ball centre, read through a grid of the facets over the laid
//! frame's x and y. Half B is held to the Bottom by the height of that
//! point: on a round bar it is the radial foot, on a flat it is the
//! foot of the flat's normal, on a wall it stands at the centre's own
//! height.
//!
//! Provenance: our own design; the closest point of a triangle
//! (Ericson, Real-Time Collision Detection, 2005) and a uniform grid
//! are textbook geometry.

use crate::finishing3d::closest_pt_tri;
use crate::geometry::{Point3, Triangle};

/// Cells per side of the grid at most, and the facet references it may
/// hold in all: a soup of huge facets costs a coarser grid, never an
/// unbounded one.
const MAX_SIDE: usize = 64;
const MAX_REFS: usize = 4_000_000;

/// The facets of the model in the laid frame, binned over x and y, and
/// the reach a touching ball's centre stands within.
pub(super) struct Contact<'a> {
    facets: &'a [Triangle],
    reach: f64,
    r: f64,
    origin: [f64; 2],
    cell: [f64; 2],
    side: usize,
    cells: Vec<Vec<u32>>,
}

impl<'a> Contact<'a> {
    /// The index of `facets` for a ball of radius `r` planned at the
    /// tolerance `tol`. A model with no finite extent gives an empty
    /// index: every reading is then None.
    pub(super) fn of(facets: &'a [Triangle], r: f64, tol: f64) -> Contact<'a> {
        let pad = (4.0 * tol).max(0.05 * r);
        let reach = if r.is_finite() && pad.is_finite() && r > 0.0 { r + pad.max(0.0) } else { 0.0 };
        let mut index = Contact { facets, reach, r: if reach > 0.0 { r } else { 0.0 }, origin: [0.0; 2], cell: [1.0; 2], side: 0, cells: Vec::new() };
        let boxes: Vec<Option<[f64; 4]>> = facets.iter().map(span).collect();
        let (lo, hi) = boxes.iter().flatten().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(l, h), b| {
            ([l[0].min(b[0]), l[1].min(b[2])], [h[0].max(b[1]), h[1].max(b[3])])
        });
        if !(reach > 0.0 && lo[0] <= hi[0] && lo[1] <= hi[1]) || facets.len() > u32::MAX as usize {
            return index;
        }
        index.origin = lo;
        let mut side = MAX_SIDE;
        loop {
            // A cell is never narrower than the query, so a query reads
            // at most two cells along each side.
            index.cell = [0, 1].map(|k| ((hi[k] - lo[k]) / side as f64).max(2.0 * reach));
            index.side = side;
            let refs: usize = boxes.iter().flatten().map(|b| index.cells_of(b).map_or(0, |(i, j)| i.count() * j.count())).sum();
            if refs <= MAX_REFS || side == 1 {
                break;
            }
            side /= 2;
        }
        index.cells = vec![Vec::new(); index.side * index.side];
        for (n, b) in boxes.iter().enumerate() {
            let Some((is, js)) = b.as_ref().and_then(|b| index.cells_of(b)) else { continue };
            for i in is {
                for j in js.clone() {
                    if let Some(cell) = index.cells.get_mut(i * index.side + j) {
                        cell.push(n as u32);
                    }
                }
            }
        }
        index
    }

    /// The spacing to read [`Contact::height`] at along a pass (#4866).
    /// A ball that touches a facet at one point of the pass reads that
    /// facet at each point within `sqrt(reach^2 - r^2)` of it: readings
    /// that close cannot step over a surface the ball touches between
    /// them. Infinite for an empty index: the radial fallback changes
    /// at most once along a chord.
    pub(super) fn step(&self) -> f64 {
        let s = (self.reach * self.reach - self.r * self.r).max(0.0).sqrt();
        if self.side > 0 && s.is_finite() && s > 0.0 { s } else { f64::INFINITY }
    }

    /// The cell ranges the box `[x0, x1, y0, y1]` reaches.
    fn cells_of(&self, b: &[f64; 4]) -> Option<(std::ops::RangeInclusive<usize>, std::ops::RangeInclusive<usize>)> {
        if self.side == 0 {
            return None;
        }
        let at = |v: f64, k: usize| ((v - self.origin[k]) / self.cell[k]).floor().clamp(0.0, (self.side - 1) as f64) as usize;
        Some((at(b[0], 0)..=at(b[1], 0), at(b[2], 1)..=at(b[3], 1)))
    }

    /// The height (laid frame z) of the model point nearest the ball
    /// centre `c`: where a ball that touches the model there touches
    /// it. Of two points equally near, the higher. None where no facet
    /// stands within the reach of `c` - the ball touches nothing the
    /// model states.
    pub(super) fn height(&self, c: Point3) -> Option<f64> {
        if !(c.x.is_finite() && c.y.is_finite() && c.z.is_finite()) {
            return None;
        }
        let d = self.reach;
        let (is, js) = self.cells_of(&[c.x - d, c.x + d, c.y - d, c.y + d])?;
        let mut best: Option<(f64, f64)> = None; // (distance squared, z)
        for i in is {
            for j in js.clone() {
                for n in self.cells.get(i * self.side + j).into_iter().flatten() {
                    let Some(t) = self.facets.get(*n as usize) else { continue };
                    let q = closest_pt_tri(c, &[t.a, t.b, t.c]);
                    let d2 = (q - c).dot(q - c);
                    if !(d2.is_finite() && d2 <= d * d) {
                        continue;
                    }
                    let nearer = best.is_none_or(|(b2, z)| d2 < b2 - 1e-9 || (d2 <= b2 + 1e-9 && q.z > z));
                    if nearer {
                        best = Some((best.map_or(d2, |(b2, _)| b2.min(d2)), q.z));
                    }
                }
            }
        }
        best.map(|(_, z)| z)
    }
}

/// The x and y extent of a facet, `[x0, x1, y0, y1]`; None for a facet
/// with a corner that is not finite.
fn span(t: &Triangle) -> Option<[f64; 4]> {
    let ps = [t.a, t.b, t.c];
    if !ps.iter().all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite()) {
        return None;
    }
    let (x, y) = (ps.map(|p| p.x), ps.map(|p| p.y));
    let (lo, hi) = (|v: [f64; 3]| v[0].min(v[1]).min(v[2]), |v: [f64; 3]| v[0].max(v[1]).max(v[2]));
    Some([lo(x), hi(x), lo(y), hi(y)])
}
