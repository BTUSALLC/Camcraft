//! The plasma cut's tabbed contours (#4585): a closed contour held by
//! tabs is cut as the stretches between its tab gaps, the torch struck
//! and put out once per stretch, each led in and out straight along the
//! waste normal. A tab on a hole the small-hole rule cuts, or on a
//! contour that carries a start or exit pick, is refused by name.
//!
//! Provenance: general plasma practice (tabs or micro-joints hold a
//! small part in the skeleton so it cannot tip up into the torch; the
//! SheetCam plasma manual, behaviour only) over the shared tab engine
//! ([`crate::sheet::tabs`]). Our own code.

use crate::cl::ContourRole;
use crate::geo2d::{Point2, Region};
use crate::machining2d::GenError;
use crate::path_picks::PickRole;
use crate::sheet::lead::{lead, ride, LeadAsk, LEAD_TRIES};
use crate::sheet::nest::Contour;
use crate::sheet::ring::unit;
use crate::sheet::tabs::{self, Gap};
use crate::sheet::Voice;

use super::emit::{is_small, Plan};
use super::picks::Ask;
use super::PlasmaParams;

fn invalid(why: String) -> GenError {
    Voice::PLASMA.invalid(why)
}

/// Plan the stretches of contour `c` between the tab `gaps` on its kerf
/// `ring` (counter-clockwise). One plan per stretch, in cut order.
pub(super) fn plan(
    c: &Contour,
    (ring, gaps): (&[Point2], &[Gap]),
    p: &PlasmaParams,
    ask: Ask,
    forbidden: Option<&Region>,
    notes: &mut Vec<String>,
    label: &str,
) -> Result<Vec<Plan>, GenError> {
    let inner = c.role == ContourRole::Inner;
    let ccw = inner != p.reversed;
    let held = gaps.first().map_or_else(|| "a tab".to_owned(), Gap::name);
    if is_small(c, p) {
        return Err(invalid(format!(
            "{label} is a small hole and carries {held} - the small-hole rule cuts a hole in one pass from its centre, so no tab can hold its slug; move the tab off the hole, or lower the small-hole diameter"
        )));
    }
    if let Some(at) = ask.start.map(|q| q.at(PickRole::Start)).or_else(|| ask.exit.map(|q| q.at(PickRole::Exit))) {
        return Err(invalid(format!(
            "{at}: {label} is held by tabs - each stretch between two tabs is pierced on its own, so the cut has no one start or exit; clear the point, or take the tabs off this contour"
        )));
    }
    // The waste side: the ring's interior is on the left of a CCW walk;
    // a hole's waste is its interior, an outline's its exterior.
    let waste = |t: Point2| if inner == ccw { Point2::new(-t.y, t.x) } else { Point2::new(t.y, -t.x) };
    // The stretches come in the ring's counter-clockwise order. Cut them
    // in the order of travel, so each hop is over one tab only and the
    // spans of the contour walk once round it.
    let mut runs = tabs::stretches(ring, gaps, ccw);
    if !ccw {
        runs.reverse();
    }
    let mut out = Vec::with_capacity(runs.len());
    for (j, run) in runs.iter().enumerate() {
        let n = run.len();
        if n < 2 {
            continue;
        }
        let (s, e) = (run[0], run[n - 1]);
        let (t_in, t_out) = (unit(s, run[1]), unit(run[n - 2], e));
        let here = format!("{label} stretch {}", j + 1);
        // Straight leads only: an arc lead-in comes from behind its
        // start and an arc lead-out runs on past its end - into the gap -
        // and the two kerfs under one tab could cut the tab free.
        let ask_in = LeadAsk { s, t: t_in, n: waste(t_in), len: p.lead_in, straight: true, entry: true };
        let ask_out = LeadAsk { s: e, t: t_out, n: waste(t_out), len: p.lead_out, straight: true, entry: false };
        let refuse = |end: &str| invalid(format!("{here}: the lead-{end} beside a tab finds no room - move the tab, or shorten the lead"));
        let (pierce, lead_in) = lead(ask_in, forbidden, LEAD_TRIES, notes, ("plasma", &here)).ok_or_else(|| refuse("in"))?;
        let (_, lead_out) = lead(ask_out, forbidden, LEAD_TRIES, notes, ("plasma", &here)).ok_or_else(|| refuse("out"))?;
        let (n_in, n_out) = (lead_in.len(), lead_out.len());
        let mut lit = lead_in;
        lit.extend(ride(run));
        lit.extend(lead_out);
        // The path rules read this stretch's corners on the part contour
        // under it, as an open run.
        let under = Contour::run(tabs::under(&c.pts, run, ccw));
        out.push(Plan { pierce, lit, small: None, comp: None, n_in, n_out, lap: 0.0, under: Some(under) });
    }
    notes.push(format!(
        "plasma: {label} is held by {} tab(s) - cut as {} stretch(es), the torch struck once for each, led in and out straight",
        gaps.len(),
        out.len()
    ));
    if p.control_comp {
        notes.push(format!(
            "plasma: {label} (tabbed) rides the computer's kerf offset - each stretch is too short a G41/G42 span to trust"
        ));
    }
    Ok(out)
}
