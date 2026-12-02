//! Corner loops and the contour overcut of the sheet cuts (#4584): at a
//! sharp outside corner the cut runs on straight past the corner into
//! the scrap, turns there (a triangle or an arc) and comes back onto the
//! next edge straight, so a lagging arc or jet does not round the
//! corner off; and a closed contour's cut runs on past its start, so no
//! nub is left where it closes.
//!
//! Provenance: plain 2D geometry of our own (two offset lines, their
//! meeting point, a circle that touches both). The behaviour - a loop
//! in the scrap at a sharp outside corner, a closed path cut on past
//! its start - is general plasma, waterjet and laser practice as the
//! public SheetCam TNG plasma manual and the LightBurn documentation
//! describe it; no vendor implementation or output was read.

use crate::cl::ContourRole;
use crate::geo2d::{Point2, Region};
use crate::machining2d::GenError;

use super::lead::{clear, cross, ride, Piece, LEAD_TRIES};
use super::nest::Contour;
use super::ring::{along, dist, unit};
use super::Voice;

/// How far (mm) a kerf ring may stand from a corner's round join and
/// still be read as that join.
const ON_RING: f64 = 0.02;
/// How far apart (mm) a loop is sampled for its room test.
const STEP: f64 = 0.25;
/// The sharpest turn (degrees) that takes a loop: past it the two
/// offset edges meet too far out to trust.
pub const MAX_TURN: f64 = 170.0;

/// The shape of a corner loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoopShape {
    /// Straight out, straight across, straight back.
    #[default]
    Triangle,
    /// Straight out, round on one arc, straight back.
    Arc,
}

impl LoopShape {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            LoopShape::Triangle => "triangle",
            LoopShape::Arc => "arc",
        }
    }
}

/// Corner loops: an outside corner that turns the cut by `min_angle`
/// degrees or more takes a loop. `size` is its straight run from the
/// offset-edge intersection; an arc reaches farther into the scrap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerLoops {
    pub min_angle: f64,
    pub size: f64,
    pub shape: LoopShape,
}

/// What a closed contour's cut does beside its plain lap: loops at its
/// sharp outside corners, and an overcut past its start (mm, 0 = none).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContourFinish {
    pub corner_loops: Option<CornerLoops>,
    pub overcut: f64,
}

impl ContourFinish {
    /// No loops and no overcut: the plain lap.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        self.corner_loops.is_none() && self.overcut == 0.0
    }

    /// The first number out of range, by name; `None` when all are in.
    #[must_use]
    pub fn refusal(&self) -> Option<String> {
        if !(self.overcut.is_finite() && self.overcut >= 0.0) {
            return Some(format!("the overcut must be zero or more (it is {})", self.overcut));
        }
        let l = self.corner_loops?;
        if !(l.min_angle.is_finite() && l.min_angle > 0.0 && l.min_angle < 180.0) {
            return Some(format!(
                "the minimum corner angle of the corner loops must lie between 0 and 180 degrees (it is {})",
                l.min_angle
            ));
        }
        if !(l.size.is_finite() && l.size > 0.0) {
            return Some(format!("the corner loop size must be a positive number (it is {})", l.size));
        }
        None
    }

    /// [`Self::refusal`], then the pair the control cannot take: a loop
    /// or an overcut is cut on the computer's offset path, and G41/G42
    /// programs the part contour.
    #[must_use]
    pub fn refusal_under(&self, control_comp: bool) -> Option<String> {
        self.refusal().or_else(|| {
            (control_comp && !self.is_plain()).then(|| {
                "corner loops and the overcut are cut on the computer's kerf offset - turn control compensation (G41/G42) off, or the corner loops and the overcut off".into()
            })
        })
    }

    /// The door: every refusal of the numbers by name, in the cut's voice.
    pub fn door(&self, control_comp: bool, v: Voice) -> Result<(), GenError> {
        self.refusal_under(control_comp).map_or(Ok(()), |why| Err(v.invalid(why)))
    }
}

/// Where a closed contour's ride is laid: the contour, the kerf radius,
/// the travel direction, the region the kerf must stay out of, and who
/// speaks.
#[derive(Clone, Copy)]
pub struct Seat<'a> {
    pub c: &'a Contour,
    pub r: f64,
    pub ccw: bool,
    pub forbidden: Option<&'a Region>,
    pub voice: Voice,
    pub label: &'a str,
}

/// One loop, seated on the walk: it replaces the round join between
/// walk positions `a` and `b`; the ride reaches `x` (where the two
/// offset edges meet), rides `pieces` and stands on `x` again.
pub(super) struct Cut {
    pub(super) a: f64,
    pub(super) b: f64,
    pub(super) x: Point2,
    pub(super) pieces: Vec<Piece>,
}

fn add(p: Point2, d: Point2, k: f64) -> Point2 {
    Point2::new(p.x + d.x * k, p.y + d.y * k)
}

fn finite(p: Point2) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

/// The loop's geometry is all finite numbers: each test point, each
/// piece end and arc centre, and each piece's length from `x` on. A
/// huge but finite size can overflow there (#5068).
fn finite_loop(x: Point2, pieces: &[Piece], samples: &[Point2]) -> bool {
    let mut at = x;
    samples.iter().all(|q| finite(*q))
        && pieces.iter().all(|piece| {
            let centre_ok = match piece {
                Piece::Arc { center, .. } => finite(*center),
                Piece::Line(_) => true,
            };
            let to = piece.to();
            let ok = centre_ok && finite(to) && dist(at, to).is_finite();
            at = to;
            ok
        })
}

/// The loops in walk order, less each one whose join starts before the
/// join of the loop laid before it ends: two loops never share a stretch
/// of the walk. A kerf ring of the offset never seats two joins so; the
/// guard holds for a walk that does.
pub(super) fn disjoint(mut cuts: Vec<Cut>, notes: &mut Vec<String>, short: &str, label: &str) -> Vec<Cut> {
    cuts.sort_by(|p, q| p.a.total_cmp(&q.a));
    let mut reached = 0.0f64;
    let mut kept = Vec::with_capacity(cuts.len());
    for cut in cuts {
        if cut.a < reached {
            notes.push(format!(
                "{short}: {label} takes no corner loop at X{:.3} Y{:.3} - it would overlap the loop before it",
                cut.x.x, cut.x.y
            ));
            continue;
        }
        reached = cut.b;
        kept.push(cut);
    }
    kept
}

/// The walk position (segment index + fraction) of the point of `walk`
/// nearest `p`, when it stands on the walk.
fn locate(walk: &[Point2], p: Point2) -> Option<f64> {
    let mut best = (f64::INFINITY, 0.0);
    for (i, w) in walk.windows(2).enumerate() {
        let (dx, dy) = (w[1].x - w[0].x, w[1].y - w[0].y);
        let dd = dx * dx + dy * dy;
        let t = if dd > 0.0 { (((p.x - w[0].x) * dx + (p.y - w[0].y) * dy) / dd).clamp(0.0, 1.0) } else { 0.0 };
        let d = dist(p, Point2::new(w[0].x + t * dx, w[0].y + t * dy));
        if d < best.0 {
            best = (d, i as f64 + t);
        }
    }
    (best.0 <= ON_RING).then_some(best.1)
}

fn sample_line(a: Point2, b: Point2, out: &mut Vec<Point2>) {
    let k = (dist(a, b) / STEP).ceil().clamp(1.0, 4096.0) as u32;
    out.extend((0..=k).map(|j| add(a, Point2::new(b.x - a.x, b.y - a.y), f64::from(j) / f64::from(k))));
}

/// One corner of the travel: the travel into and out of it, the waste
/// normal of the edge into it and the turn (radians).
#[derive(Clone, Copy)]
struct Corner {
    e1: Point2,
    e2: Point2,
    n1: Point2,
    turn: f64,
}

/// The loop of size `l` at a corner whose offset edges meet at `x`: its
/// pieces from `x` back to `x`, and the points its room is tested by.
fn shape(k: Corner, x: Point2, l: f64, shape: LoopShape) -> (Vec<Piece>, Vec<Point2>) {
    let (p1, p2) = (add(x, k.e1, l), add(x, k.e2, -l));
    let mut samples = Vec::new();
    sample_line(x, p1, &mut samples);
    let mut pieces = vec![Piece::Line(p1)];
    // The circle that touches both offset edges `l` from `x`; a turn
    // too flat for one (never reached past the minimum angle's door)
    // takes the triangle.
    let rho = l / (k.turn * 0.5).tan();
    if shape == LoopShape::Arc && rho.is_finite() && rho > 1e-9 {
        let c = add(p1, k.n1, rho);
        let mid = add(c, unit(x, c), rho);
        // The loop turns against the corner, the long way round.
        let ccw = cross(k.e1, k.e2) < 0.0;
        let sweep = (std::f64::consts::TAU - k.turn) * if ccw { 1.0 } else { -1.0 };
        let a0 = (p1.y - c.y).atan2(p1.x - c.x);
        let n = ((rho * sweep.abs()) / STEP).ceil().clamp(8.0, 4096.0) as u32;
        samples.extend((0..=n).map(|j| {
            let t = a0 + sweep * f64::from(j) / f64::from(n);
            Point2::new(c.x + rho * t.cos(), c.y + rho * t.sin())
        }));
        pieces.push(Piece::Arc { to: mid, center: c, ccw });
        pieces.push(Piece::Arc { to: p2, center: c, ccw });
    } else {
        sample_line(p1, p2, &mut samples);
        pieces.push(Piece::Line(p2));
    }
    sample_line(p2, x, &mut samples);
    pieces.push(Piece::Line(x));
    (pieces, samples)
}

/// The ride of the closed `walk` of a contour's kerf ring as pieces,
/// with a loop at each sharp outside corner. A loop that finds no room
/// in the scrap is halved, said in the notes, and refused by name when
/// even the shortest try would carry the kerf onto the part or a
/// neighbour part. With no loops asked this is the plain ride.
pub fn ride_looped(walk: &[Point2], loops: Option<&CornerLoops>, seat: Seat<'_>, notes: &mut Vec<String>) -> Result<Vec<Piece>, GenError> {
    let Some(loops) = loops else {
        return Ok(ride(walk));
    };
    let Seat { c, r, ccw, forbidden, voice, label } = seat;
    let short = voice.short;
    let inner = c.role == ContourRole::Inner;
    let n = c.pts.len();
    let nom = |i: usize| if ccw { c.pts[i % n] } else { c.pts[(2 * n - 1 - i % n) % n] };
    let mut cuts: Vec<Cut> = Vec::new();
    for i in 0..n {
        let (u, v, w) = (nom(i + n - 1), nom(i), nom(i + 1));
        if dist(u, v) < 1e-9 || dist(v, w) < 1e-9 {
            continue;
        }
        let (e1, e2) = (unit(u, v), unit(v, w));
        // The waste side: a hole's waste is its interior, an outline's
        // its exterior; a CCW walk has its ring's interior on the left.
        let waste = |t: Point2| if inner == ccw { Point2::new(-t.y, t.x) } else { Point2::new(t.y, -t.x) };
        let (n1, n2) = (waste(e1), waste(e2));
        let turn = (e1.x * e2.x + e1.y * e2.y).clamp(-1.0, 1.0).acos();
        // An outside corner turns the travel away from the waste.
        if e2.x * n1.x + e2.y * n1.y >= 0.0 || turn.to_degrees() + 1e-9 < loops.min_angle {
            continue;
        }
        let at = format!("X{:.3} Y{:.3}", v.x, v.y);
        if turn.to_degrees() > MAX_TURN {
            notes.push(format!(
                "{short}: {label} takes no corner loop at {at} - the corner turns {:.1} degrees, past the {MAX_TURN:.0} degrees a loop is laid at",
                turn.to_degrees()
            ));
            continue;
        }
        let (a, b) = (add(v, n1, r), add(v, n2, r));
        // The round join the loop replaces: on the walk from `a` to
        // `b`, every vertex between them a kerf radius from the corner.
        let seated = locate(walk, a).zip(locate(walk, b)).filter(|(pa, pb)| {
            pa < pb && walk.iter().enumerate().all(|(j, q)| (j as f64) <= *pa || (j as f64) >= *pb || (dist(*q, v) - r).abs() <= ON_RING)
        });
        let Some((pa, pb)) = seated else {
            notes.push(format!(
                "{short}: {label} takes no corner loop at {at} - the cut starts on that corner, or the kerf offset does not round it"
            ));
            continue;
        };
        let x = add(a, e1, r * (turn * 0.5).tan());
        let k = Corner { e1, e2, n1, turn };
        let mut l = loops.size;
        let mut fit = None;
        for _ in 0..LEAD_TRIES {
            let (pieces, mut samples) = shape(k, x, l, loops.shape);
            sample_line(a, x, &mut samples);
            sample_line(x, b, &mut samples);
            // A loop with no finite geometry has no room test either:
            // refuse it by name, never cut it or call it clear.
            if !finite_loop(x, &pieces, &samples) {
                return Err(voice.invalid(format!(
                    "{label}: the corner loop at {at} gives no finite geometry at {l:e} mm - the numbers overflow; lower the corner loop size"
                )));
            }
            if clear(forbidden, &samples) {
                fit = Some(pieces);
                break;
            }
            l *= 0.5;
        }
        let Some(pieces) = fit else {
            return Err(voice.invalid(format!(
                "{label}: the corner loop at {at} finds no room in the scrap, even shortened to {:.3} mm - the kerf would reach the part or a neighbour part; lower the corner loop size, raise the minimum corner angle, or turn the corner loops off",
                l * 2.0
            )));
        };
        if l < loops.size {
            notes.push(format!(
                "{short}: {label} corner loop at {at} shortened to {l:.3} mm - the stated {:.3} mm found no room in the scrap",
                loops.size
            ));
        }
        cuts.push(Cut { a: pa, b: pb, x, pieces });
    }
    let mut out: Vec<Piece> = Vec::new();
    let mut laid = 0usize;
    let mut reach = 0.0f64;
    // The ride so far stands on `cur`; `next` is the first walk vertex
    // not yet ridden.
    let (mut cur, mut next) = (walk.first().copied(), 1usize);
    let push = |p: Point2, sub: &mut Vec<Point2>| {
        if sub.last().is_none_or(|q| dist(*q, p) > 1e-9) {
            sub.push(p);
        }
    };
    for cut in disjoint(cuts, notes, short, label) {
        let mut sub: Vec<Point2> = cur.into_iter().collect();
        let last = cut.a.floor() as usize;
        for q in walk.iter().take(last + 1).skip(next) {
            push(*q, &mut sub);
        }
        push(cut.x, &mut sub);
        out.extend(ride(&sub));
        // The arc midpoint is its farthest point from the intersection.
        // It is an explicit endpoint; triangle extrema are endpoints too.
        for piece in &cut.pieces {
            reach = reach.max(dist(cut.x, piece.to()));
        }
        out.extend(cut.pieces);
        cur = Some(cut.x);
        next = cut.b.floor() as usize + 1;
        laid += 1;
    }
    let mut sub: Vec<Point2> = cur.into_iter().collect();
    for q in walk.iter().skip(next) {
        push(*q, &mut sub);
    }
    out.extend(ride(&sub));
    if laid > 0 {
        notes.push(format!(
            "{short}: {label} takes {laid} corner loop(s) in the scrap ({}, maximum reach {:.3} mm from the offset-edge intersection) at its outside corners of {:.1} degrees and more",
            loops.shape.word(),
            reach,
            loops.min_angle
        ));
    }
    Ok(out)
}

/// The overcut of a closed `walk`: the first `overcut` mm of it again,
/// as the points after its start (empty for no overcut). An overcut
/// longer than the lap is refused by name - it would be cut short with
/// no word.
pub fn overcut_tail(walk: &[Point2], overcut: f64, v: Voice, label: &str) -> Result<Vec<Point2>, GenError> {
    if overcut <= 0.0 {
        return Ok(Vec::new());
    }
    let lap: f64 = walk.windows(2).map(|w| dist(w[0], w[1])).sum();
    if overcut > lap + 1e-9 {
        return Err(v.invalid(format!(
            "{label} walks {lap:.3} mm all round, shorter than its {overcut:.3} mm overcut - shorten the overcut"
        )));
    }
    Ok(along(walk, overcut))
}
