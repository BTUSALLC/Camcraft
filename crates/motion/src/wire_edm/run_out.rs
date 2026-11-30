//! The open run's run-out judged exactly against the stock (#4848): the
//! straight line the wire is threaded along (or leaves by) is split at
//! every crossing with a stock loop edge, and each piece - wholly inside
//! or wholly outside the stock - is judged at its own interior points.
//! So stock narrower than any fixed sample spacing (a thin rib or wall on
//! the run-out line) is still seen; the same split as the open run's
//! enters-stock check (#4763).
//!
//! Provenance: plain 2D geometry (segment-segment intersection by the
//! cross-product form, a polygon point-in and point-to-edge distance).
//! Our own code; no vendor post, control manual or CAM product behaviour
//! was consulted.

use crate::geo2d::{Point2, Region};

use super::open::EDGE_TOL;
use super::ring::dist;

/// Interior witnesses for each piece (the midpoint is one of them).
const PIECE_SAMPLES: u32 = 8;

/// The parameters `t` in `[0, 1]` where the segment `p`-`q` crosses a
/// stock loop edge, with both ends, in order.
fn cuts(stock: &Region, p: Point2, q: Point2) -> Vec<f64> {
    let mut ts = vec![0.0, 1.0];
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    for l in stock.loops() {
        let pts = l.points();
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let (ex, ey) = (b.x - a.x, b.y - a.y);
            let den = dx * ey - dy * ex;
            // A parallel or collinear edge has no single crossing; the
            // pieces' interior points still read the stock along it.
            if den == 0.0 || !den.is_finite() {
                continue;
            }
            let t = ((a.x - p.x) * ey - (a.y - p.y) * ex) / den;
            let u = ((a.x - p.x) * dy - (a.y - p.y) * dx) / den;
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                ts.push(t);
            }
        }
    }
    ts.sort_by(f64::total_cmp);
    ts
}

/// What a run-out cuts that it may not.
pub(super) enum RunOutCut {
    /// The stock at the run's own end, deeper than the kerf offset the
    /// wire already stands in there.
    PastEnd(Point2),
    /// Stock the wire meets again after it left the run's end - a rib, a
    /// wall or a corner of the stock on the run-out line.
    Crosses(Point2, f64),
}

/// Judge the run-out `from`-`to` against the stock. `depth` is the signed
/// depth inside the stock (positive inside). The piece that holds the
/// run's end (it starts within `EDGE_TOL` of `from`) may stand up to the
/// kerf offset `k` deep - the wire's own kerf at the run's end; every
/// other piece may not enter the stock at all (more than `EDGE_TOL`).
pub(super) fn run_out_cut(stock: &Region, from: Point2, to: Point2, k: f64, depth: impl Fn(Point2) -> f64) -> Option<RunOutCut> {
    let len = dist(from, to);
    let at = |t: f64| Point2::new(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
    let ts = cuts(stock, from, to);
    for w in ts.windows(2) {
        let (a, b) = (w[0], w[1]);
        // Only the piece that holds the run's end (it starts at `from`, or
        // within the edge tolerance of it) is the wire's own kerf; a piece
        // that starts later is stock met again, however close (#4858).
        let lead = a * len <= EDGE_TOL;
        for j in 1..PIECE_SAMPLES {
            let q = at(a + (b - a) * f64::from(j) / f64::from(PIECE_SAMPLES));
            let d = depth(q);
            if lead && d > k + EDGE_TOL {
                return Some(RunOutCut::PastEnd(q));
            }
            if !lead && d > EDGE_TOL {
                return Some(RunOutCut::Crosses(q, d));
            }
        }
    }
    None
}
