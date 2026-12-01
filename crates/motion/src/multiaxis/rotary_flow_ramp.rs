//! The Rotary Flow seam ramp (#5084): how pass k reaches pass k + 1
//! inside a band when the link style is `Spiral`. The straight blend
//! in the developed `(cross fraction t, place x)` square from
//! `(x0, t0)` - the end of pass k - to `(x1, t1)` - the start of
//! pass k + 1. Every station is a blend-track read pushed out along
//! its radial until the closest-point oracle clears, chorded within
//! `tol` by the same walk the passes use, so the ramp rides the band
//! surface exactly like a pass does: the cross advance is the seam's
//! own pitch (`t1 - t0`, one stepover of the band's division), never
//! a hop off it. A station the ramp cannot certify is the caller's
//! Lift hop fallback, named by [`seam_link`]; the caller emits the
//! hop and says so in the notes - the GapLink ladder's own law.
//!
//! Provenance: helical links of pocket milling (constant pitch per
//! turn) and 3D morph spirals translated to the developed cylindrical
//! band; the chord walk and the push-out are the pass module's own
//! laws. No vendor material consulted.

use crate::geometry::{Point3, Triangle};
use crate::machining2d::GenError;

use super::axis::Axis;
use super::rotary_flow_pass::{PUSH_CAP, PassOut, PushFail, Walk, ball_center, blend_track, station};
use super::rotary_flow_unwrap::{Basis, Unwrapped};

/// The world station of the blend at cross fraction `t`, place `x` -
/// the read the caller uses to judge whether the pair's lap seam
/// closes on itself (the seam endpoints within the corner-lattice
/// dust).
pub(super) fn blend_station(
    ax: &Axis,
    basis: &Basis,
    a: &Unwrapped,
    b: &Unwrapped,
    t: f64,
    x: f64,
) -> Point3 {
    let (th, v, rho) = blend_track(a, b, t, x);
    station(ax, basis, th, v, rho)
}

/// The seam ramp between two flow passes (#5084). For a
/// developed-CLOSED pair the caller reads the short tail ramp (`x`
/// held at the lap seam); for an open one the straight diagonal - and
/// a refused station falls back to the caller's hop.
#[allow(clippy::too_many_arguments)] // one seam's flat read
pub(super) fn flow_ramp(
    ax: &Axis,
    basis: &Basis,
    facets: &[Triangle],
    boxes: &[[f64; 6]],
    a: &Unwrapped,
    b: &Unwrapped,
    x0: f64,
    t0: f64,
    x1: f64,
    t1: f64,
    r: f64,
    tol: f64,
) -> Result<PassOut, GenError> {
    let at = |f: f64| -> Result<Point3, GenError> {
        let x = x0 + (x1 - x0) * f;
        let t = t0 + (t1 - t0) * f;
        let (th, v, rho) = blend_track(a, b, t, x);
        ball_center(ax, basis, facets, boxes, th, v, rho, r, tol).map_err(|why| {
            let msg = match why {
                PushFail::Blocked => format!(
                    "the spiral seam at cross {t:.2} place {x:.2} cannot push the ball clear \
                     within {PUSH_CAP} radii - the band is narrower than the tool there"
                ),
                PushFail::Precision => format!(
                    "the spiral seam at cross {t:.2} place {x:.2} stands so far from the axis \
                     that a {:.3} mm push-out step is lost in the float spacing",
                    0.25 * r
                ),
            };
            GenError::invalid_at(format!("Rotary Flow: {msg}"), station(ax, basis, th, v, rho))
        })
    };
    // A uniform seed over the seam's own parameter; the walk bisects
    // each span to the tolerance and the swept-ball law, so the
    // figure the chords leave is the same one a pass leaves.
    const SEEDS: usize = 16;
    let p0 = at(0.0)?;
    let mut out = PassOut {
        centers: vec![p0],
        depth_capped: false,
    };
    let walk = Walk {
        at: &at,
        facets,
        boxes,
        r,
        tol,
    };
    // The last point held in a local: the walk appends behind it, and
    // a ramp always appends at least its endpoint - no panic on a
    // user path (the Prime Directive).
    let mut last = p0;
    for s in 0..SEEDS {
        let fa = s as f64 / SEEDS as f64;
        let fb = (s + 1) as f64 / SEEDS as f64;
        let pb = if s + 1 == SEEDS { at(1.0)? } else { at(fb)? };
        walk.flatten(fa, last, fb, pb, 0, &mut out)?;
        last = pb;
    }
    Ok(out)
}

/// The band loop's read of one seam: the ramp the surface certifies,
/// or the Lift hop with the reason the ramp was refused - the note's
/// own words.
pub(super) enum SeamLink {
    Ramp {
        centers: Vec<Point3>,
        depth_capped: bool,
    },
    Hop {
        why: String,
    },
}

/// The #5084 spiral link, read for seam `e - 1 -> e` of a band whose
/// pass division is `count`: does the pair's lap seam close on itself
/// in the development? A pair whose end station and start station
/// meet at one place (the closed-ring pick) takes the short tail ramp
/// at the seam; an open one walks the straight diagonal. Both live in
/// the same `(place, cross)` square the passes live in, so a seam the
/// ramp cannot certify falls back to the caller's hop.
#[allow(clippy::too_many_arguments)] // one seam's flat read
pub(super) fn seam_link(
    ax: &Axis,
    basis: &Basis,
    facets: &[Triangle],
    boxes: &[[f64; 6]],
    a: &Unwrapped,
    b: &Unwrapped,
    i_prev: usize,
    count: usize,
    climb: bool,
    cell: f64,
    r: f64,
    tol: f64,
) -> SeamLink {
    let seam_closed = {
        let end_station = blend_station(ax, basis, a, b, 0.5, 1.0);
        let start_station = blend_station(ax, basis, a, b, 0.5, 0.0);
        let d = end_station - start_station;
        d.dot(d).sqrt() <= cell
    };
    let (t0, t1) = (
        i_prev as f64 / (count - 1) as f64,
        (i_prev + 1) as f64 / (count - 1) as f64,
    );
    let (x0, x1) = if seam_closed {
        let x_end = if climb { 1.0 } else { 0.0 };
        (x_end, x_end)
    } else if climb {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    };
    match flow_ramp(ax, basis, facets, boxes, a, b, x0, t0, x1, t1, r, tol) {
        Ok(out) if out.centers.len() >= 2 => SeamLink::Ramp {
            centers: out.centers,
            depth_capped: out.depth_capped,
        },
        Ok(_) => SeamLink::Hop {
            why: "Rotary Flow: the spiral seam held no chord to walk".into(),
        },
        Err(why) => SeamLink::Hop { why: format!("{why}") },
    }
}
