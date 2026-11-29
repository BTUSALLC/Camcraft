//! The #3490 review's ONE law for the radial band: after band selection
//! or trim, the WHOLE kept cut ladder is checked end to end. Every cut
//! tip must stand inside the stated band by its REAL radius, or the
//! operation refuses and names the move and its radius.
//!
//! A tip whose ball center crosses the axis stands at `|rho|`, never at
//! 0: the real-radius read this module is handed is the one every band
//! decision uses, so a clamp cannot call a crossed tip covered. The
//! guard sits at the selector's door in the generator, which a stale or
//! hand-edited project file cannot bypass, and it runs after selection
//! rather than on one span. Rapids are air and stay with the envelope
//! law; the kept Feed/Plunge tips are the band's law.
//!
//! Provenance: the Prime Directive's "correct, or visibly refused",
//! applied to the band of cylinders from public turning practice. Nothing
//! of any vendor's consulted.

use crate::cl::{MoveKind, Toolpath};
use crate::machining2d::GenError;

use super::radial_band::band_text;

/// The error budget of the band-edge solves (ternary search and bisection)
/// and of the plan: a tip on a closed edge stands inside the band.
const EDGE_TOL: f64 = 1e-3;

/// Check every kept cut tip of `path` against the closed band `lo`..=`hi`.
/// `real_r` reads the tip's radius in the selector's own frame - the same
/// `|rho|` read the coverage test uses. `kind` names the operation.
pub(super) fn guard_band(
    path: &Toolpath,
    band: (f64, f64),
    real_r: &dyn Fn(f64, f64, f64) -> f64,
    kind: &str,
) -> Result<(), GenError> {
    let (lo, hi) = band;
    let span = format!("{} mm", band_text(lo, hi));
    let check = |i: usize, p: crate::geometry::Point3| -> Result<(), GenError> {
        let r = real_r(p.x, p.y, p.z);
        if !(r >= lo - EDGE_TOL && r <= hi + EDGE_TOL) {
            return Err(GenError::invalid_at(
                format!(
                    "{kind}: its band {span} about the bar's axis refuses cut move {i}: the tip stands at radius {r:.3} mm, outside the band"
                ),
                p,
            ));
        }
        Ok(())
    };
    for (i, m) in path.moves.iter().enumerate() {
        match m.kind {
            // A kept Feed stands at cut radius on both ends. A Plunge
            // lands on a cut tip; its start is relink air, not a cut tip.
            MoveKind::Feed => {
                check(i, m.from)?;
                check(i, m.to)?;
            }
            MoveKind::Plunge => check(i, m.to)?,
            MoveKind::Rapid => {}
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "radial_guard_tests.rs"]
mod tests;
