//! A tap's way in (#5180): a tap cuts only the thread form, between the
//! hole's minor and major diameters, so a tap fed into solid stock breaks.
//! Each tapped hole is read inside the thread's minor diameter, down to
//! the tap's lowest point, as the drilling laws read material over a mouth
//! ([`super::drill_prior::material_tops`]): the raw stock first (a hole
//! the stock already has is open), then, only where it stands in the way,
//! the stock the program ahead leaves (the prior grid
//! #992 reads for a thread mill, [`super::thread_entry`]). A hole still
//! not open is refused by name.
//!
//! Provenance: public handbook tapping (the tap-drill hole is made first,
//! at least to the minor diameter, deeper than the thread); the basic
//! minor diameter of ISO 68-1 (D1 = D - 1.082532 P); the prior-grid
//! reading is #992's. No vendor material consulted.

use crate::cl::Toolpath;
use crate::drilling::Hole;
use crate::machining2d::GenError;
use super::drill_prior::{PriorCell, PriorRead};
use crate::geometry::Triangle;

/// Float slack on the grid's stored heights, mm: a column cut exactly to
/// the tap's lowest point is air there.
const Z_SLACK: f64 = 1e-6;

/// How far inside the minor circle the stock's facets are read, mm: a hole modelled at the minor diameter in flats stands a
/// sagitta inside its circle. A 6H internal thread's minor diameter
/// tolerance is several times wider.
const RIM: f64 = 0.05;

/// ISO 68-1: the basic minor diameter of an internal thread is the major
/// diameter less this many pitches (5/8 of the fundamental triangle's
/// height, twice).
const MINOR_PITCHES: f64 = 1.082_532;

/// The lowest point the path takes the tap to inside `hole` (its moves
/// whose ends stand within the hole's circle), or `None` when the path
/// never enters the hole.
fn lowest_in(path: &Toolpath, hole: &Hole) -> Option<f64> {
    let inside = |p: crate::geometry::Point3| (p.x - hole.xy.x).hypot(p.y - hole.xy.y) <= hole.radius + 1e-6;
    path.moves
        .iter()
        .flat_map(|m| [m.from, m.to])
        .filter(|p| inside(*p))
        .map(|p| p.z)
        .fold(None, |lo: Option<f64>, z| Some(lo.map_or(z, |l| l.min(z))))
}

/// Why a tapped hole is not open to the tap, by name, or `Ok` when each
/// hole the path enters is air inside the thread's minor diameter down to
/// the tap's lowest point. `diameter` and `pitch` are the tap's; `stock`
/// the raw stock's facets; `prior` the grid the setup's earlier
/// operations leave, read only where the raw stock stands in the way
/// (revolved for a lathe's axial hole). The part is not read here: the
/// stock is the material in the tap's way, and the part's own laws judge
/// a tap that enters it. No stock at all is nothing in the way. Nothing cut
/// ahead, or a program ahead that cannot be read, is refused there: an
/// unjudged hole is never air.
///
/// The stock's facets are read over the minor circle less [`RIM`]; the grid over
/// the minor circle less one cell (the lattice's own resolution: a drill
/// of exactly the minor diameter cuts every column whose centre falls
/// inside it; [`PriorRead::surface`] pads it by half a cell's diagonal,
/// still inside the minor circle).
pub(super) fn judge(
    holes: &[Hole],
    path: &Toolpath,
    diameter: f64,
    pitch: f64,
    stock: &[Triangle],
    prior: &mut PriorCell,
    revolved: bool,
) -> Result<(), GenError> {
    let minor = diameter - MINOR_PITCHES * pitch;
    for hole in holes {
        let Some(low) = lowest_in(path, hole) else {
            continue;
        };
        let (x, y) = (hole.xy.x, hole.xy.y);
        if !(minor.is_finite() && minor > 2.0 * RIM && pitch.is_finite() && pitch > 0.0) {
            return Err(GenError::Invalid(format!(
                "the hole at ({x:.3}, {y:.3}) cannot be judged for the tap: its diameter {diameter:.3} mm and pitch {pitch:.3} mm give no minor diameter"
            )));
        }
        let advice = format!(
            "a tap cuts only the thread form - add a drilling operation of at least the {minor:.3} mm minor diameter, deeper than the tap, before the tap"
        );
        let open = |top: Option<f64>| top.is_none_or(|t| t <= low + Z_SLACK);
        let r = minor * 0.5 - RIM;
        let raw = super::drill_reach::top_over(&[], stock, x, y, r, None);
        if open(raw) {
            continue;
        }
        let Some(dex) = prior.get() else {
            let raw = raw.unwrap_or(f64::NAN);
            return Err(GenError::Invalid(format!(
                "the hole at ({x:.3}, {y:.3}) is not drilled yet: the stock stands at z {raw:.3} inside it, above the tap's lowest point at z {low:.3}, and nothing ahead of the tap in this setup's program opens it, or the program ahead cannot be read - {advice}"
            )));
        };
        let read = PriorRead { dex, revolved };
        let Some(ahead) = read.surface(hole.xy, (minor * 0.5 - dex.cell.abs()).max(0.0)) else {
            return Err(GenError::Invalid(format!(
                "the hole at ({x:.3}, {y:.3}) cannot be judged: the stock the program ahead leaves is unreadable there - {advice}"
            )));
        };
        let top = super::drill_reach::top_over(&[], stock, x, y, r, Some(ahead));
        if !open(top) {
            let top = top.unwrap_or(ahead);
            return Err(GenError::Invalid(format!(
                "the hole at ({x:.3}, {y:.3}) is not drilled yet: the stock the program ahead leaves stands at z {top:.3} inside it, above the tap's lowest point at z {low:.3} - {advice}"
            )));
        }
    }
    Ok(())
}
