//! The stated-axis law of #2772 (parts 1 and 2): a rotary kind's
//! axis taken from a STATEMENT - the machine's stated rotary line
//! anchored through the work offset's origin, or the operation's own
//! stated direction - never a free fit alone. The fit (`axis.rs`)
//! reads the axis off the model's normals; a helical rotor or a
//! carving shares no such axis, while a machine's rotary line is a
//! fact about the steel, not a reading of the mesh. But a stated
//! line is JUDGED, never trusted: the model's normal lines must meet
//! it the way a surface of revolution's do - the same concurrency
//! share, coarseness gate and bearing law `axis::judge` runs on a
//! fitted line - because the radial kinds plan contact for a turned
//! surface. A line the faces disagree with would pose the radial
//! where the work is not, and on helical lobes that pose gouges (the
//! decision doc `2772-rotary-4axis-refusal` records why a looser fit
//! alone was dropped). So a disagreement refuses by name: with the
//! part's own fitted axis in the message when the model is a revolve
//! merely placed off the stated line (align the part, or move the
//! work offset), and with the freeform's 4-axis wording when no axis
//! fits at all - the radial drop, a later slice of the same issue, is
//! the answer for that work. A stated line never silently falls back
//! to a free fit: the statement is the machine's, and the refusal is
//! the honest output until a kernel can hold it.
//!
//! The SCOPED law (`judged_any_scoped` / `holds_any_scoped`, #2772's
//! later slices) is the same judge with the whole-model revolution
//! gate lifted for the ONE kind whose contact does not assume a turned
//! surface - Rotary Flow, whose band contact is a radial ball drop
//! proved against every facet (`rotary_flow_guard::prove_path`), never
//! a raster on a wall. There the stated line is judged by a CONFLICT
//! DETECTOR instead: the robust fit (`axis::report_of`, the lathe's
//! own learned pass - a miter plane, a D-flat, a keyway are set
//! aside) reads the axis the part's revolved faces agree on, and a
//! stated line that is a DIFFERENT line from it refuses with the same
//! align-the-part words - a genuinely different fitted axis is named,
//! never silently overridden. A stated line that agrees (or a model
//! the fit cannot read as a revolution at all - a freeform, the
//! reporter's screw rotor) is accepted, and the swept-ball guard keeps
//! it honest: it proves every emitted move against every facet, so a
//! wrong stated axis is refused at its own stations, never posted.
//! The relaxation lives here, shared by the consumers the generator,
//! the verify resolver and the radial heights read, so they answer for
//! one and the same line. The ring/raster kinds (Rotary Contour,
//! Parallel, Offset) keep [`judged_any`]'s whole-model gate: their
//! ladders still plan contact for a turned surface.
//!
//! Provenance: the judging law is `axis.rs`'s own (its published
//! sources); a stated rotary line through the work offset's origin is
//! the indexed-post setup law of machine-tool practice. Our own
//! design notes; nothing of any vendor's consulted.

use crate::geometry::{Point3, Triangle};
use crate::machining2d::GenError;

use super::axis::{self, data_of, judge, line, signed, Axis, Datum, Fit, REL_TOL};

/// One stated line as the caller names it (the machine's rotary
/// letter, or "the operation's stated axis") - the refusal names what
/// the model's faces disagreed with.
pub type Stated = (String, Axis);

/// A stated line, canonical: the direction unit and determinately
/// signed (`axis::signed`'s law, so a stated line and the line the
/// fit reads agree bit for bit), the origin pinned to the axis's
/// canonical foot `o . u = 0` through `anchor` (the work offset's
/// world position - the fit's own pin, so a part truly on the line
/// keeps its path). `None` when `dir` is zero or not finite; the
/// caller refuses that by name, never reads it as unstated.
#[must_use]
pub fn canonical(dir: [f64; 3], anchor: Point3) -> Option<Axis> {
    let u = signed(Point3::new(dir[0], dir[1], dir[2]))?;
    let t = anchor.dot(u);
    Some(Axis {
        origin: Point3::new(anchor.x - u.x * t, anchor.y - u.y * t, anchor.z - u.z * t),
        dir: u,
    })
}

/// Whether `facets` read as a surface of revolution about `line`, and
/// the canonical line they read about: the fit's own gate (`judge`)
/// with none of its candidate search. `None` when they do not.
#[must_use]
pub fn holds(facets: &[Triangle], line: Axis) -> Option<Axis> {
    let (data, a_total) = data_of(facets);
    holds_data(&data, a_total, line)
}

/// The first of `lines` the model's faces hold as their axis of
/// revolution, in the caller's order (a trunnion's work-turning pair
/// read in chain order); `None` when none does. The silent form of
/// [`judged_any`] for a consumer that only wants the axis (the verify
/// pass: the generator has refused the op by name already).
#[must_use]
pub fn holds_any(facets: &[Triangle], lines: &[Axis]) -> Option<Axis> {
    let (data, a_total) = data_of(facets);
    lines.iter().find_map(|l| holds_data(&data, a_total, *l))
}

/// [`holds_any`] that refuses by name when no stated line holds: the
/// disagreement refusal of #2772, worded by what the free fit says
/// about the model (its own axis when one fits, the freeform's 4-axis
/// wording when none does - the fit is ASKED here for the message
/// only, never adopted as the axis).
pub fn judged_any(facets: &[Triangle], lines: &[Stated]) -> Result<Axis, GenError> {
    let (data, a_total) = data_of(facets);
    if data.is_empty() || a_total <= 0.0 {
        return Err(GenError::Invalid(
            "rotary has no surface to read a rotation axis from".into(),
        ));
    }
    lines
        .iter()
        .find_map(|(_, l)| holds_data(&data, a_total, *l))
        .ok_or_else(|| refused(facets, lines))
}

/// [`holds_any`] scoped to the kinds whose contact does not assume a
/// turned surface (#2772, Rotary Flow): the CONFLICT DETECTOR. The
/// robust fit reads the axis the part's revolved faces agree on, with
/// the minority end features (a miter plane, a D-flat, a keyway) set
/// aside - the lathe fit's own learned tolerance. A stated line that
/// IS that line - the direction within the fit's own angular budget
/// and the lines apart within its sagitta budget - is accepted in its
/// canonical form. A trusted fit on a DIFFERENT line is none of these
/// (a revolve placed off the stated line): `None`, and the generator
/// refuses by name with the align-the-part words. And a model the fit
/// cannot read as a revolution at all - the reporter's screw rotor -
/// is a freeform: the statement is the machine's, so the first stated
/// line stands, and the swept-ball guard proves every move against
/// every facet, keeping a wrong statement honest.
#[must_use]
pub fn holds_any_scoped(facets: &[Triangle], lines: &[Axis]) -> Option<Axis> {
    let (data, a_total) = data_of(facets);
    if data.is_empty() || a_total <= 0.0 || lines.is_empty() {
        return None;
    }
    match axis::report_of(&data, a_total) {
        Ok(f) if f.trusted => {
            let fitted = f.axis;
            let dist = same_line_tol(&data, &fitted, a_total);
            lines.iter().find_map(|l| same_line(*l, &fitted, dist))
        }
        // No revolution the fit trusts: a freeform takes the stated
        // line as the machine's word.
        _ => lines.iter().find_map(|l| canonical_line(*l)),
    }
}

/// [`judged_any`] scoped the same way (the generator and the radial
/// heights read this one): the first stated line the conflict detector
/// accepts, or the refusal naming the part's own fitted axis - a
/// genuinely different axis is never silently overridden. See
/// [`holds_any_scoped`] for the law.
pub fn judged_any_scoped(facets: &[Triangle], lines: &[Stated]) -> Result<Axis, GenError> {
    let (data, a_total) = data_of(facets);
    if data.is_empty() || a_total <= 0.0 {
        return Err(GenError::Invalid(
            "rotary has no surface to read a rotation axis from".into(),
        ));
    }
    if lines.is_empty() {
        return Err(GenError::Invalid(
            "no stated rotary line was given to judge the model's faces against".into(),
        ));
    }
    match axis::report_of(&data, a_total) {
        Ok(f) if f.trusted => {
            let fitted = f.axis;
            let dist = same_line_tol(&data, &fitted, a_total);
            lines
                .iter()
                .find_map(|(_, l)| same_line(*l, &fitted, dist))
                .ok_or_else(|| refused_fit(lines, &f))
        }
        _ => lines
            .iter()
            .find_map(|(_, l)| canonical_line(*l))
            .ok_or_else(|| {
                GenError::Invalid(
                    "the stated rotary line is no direction - write it as three finite numbers, \
                     not all zero"
                        .into(),
                )
            }),
    }
}

/// The same-line distance budget: the fit's own sagitta scale about
/// the axis it read - the concurrency share of its budget that is 3 %
/// of the part's mean radius (the fit's own `line` accumulation),
/// floored like every budget here.
fn same_line_tol(data: &[Datum], fitted: &Axis, a_total: f64) -> f64 {
    let rho = line(data, fitted.dir, a_total).map_or(0.0, |(_, rho)| rho);
    (REL_TOL * rho).max(1e-9)
}

/// Whether the stated line IS the fitted line, within the fit's own
/// budgets: the directions agree (both carry `axis::signed`'s
/// determinate sign, so the angle's sine is the cross norm, and the
/// concurrency gate's own angular reach is [`REL_TOL`]) and the stated
/// line passes within `dist` of the fitted one at their feet. Returns
/// the stated line, canonical.
fn same_line(line: Axis, fitted: &Axis, dist: f64) -> Option<Axis> {
    let ax = canonical_line(line)?;
    let cr = ax.dir.cross(fitted.dir);
    if cr.dot(cr).sqrt() > REL_TOL {
        return None;
    }
    let d = ax.origin - fitted.origin;
    let t = d.dot(fitted.dir);
    let w = d - Point3::new(fitted.dir.x * t, fitted.dir.y * t, fitted.dir.z * t);
    (w.dot(w).sqrt() <= dist).then_some(ax)
}

/// One line's judgement over data already read.
fn holds_data(data: &[Datum], a_total: f64, line: Axis) -> Option<Axis> {
    if data.is_empty() || a_total <= 0.0 {
        return None;
    }
    let ax = canonical_line(line)?;
    let rho = radius_about(data, &ax)?;
    judge(data, ax, rho, a_total).map(|_| ax)
}

/// A stated line made canonical: the direction unit and determinately
/// signed (`axis::signed`'s law), the origin pinned to the line's own
/// `o . u = 0` foot - the fit's own pin, so a part truly on the line
/// keeps its path. `None` when the direction is no direction.
fn canonical_line(line: Axis) -> Option<Axis> {
    let u = signed(line.dir)?;
    let t = line.origin.dot(u);
    Some(Axis {
        origin: Point3::new(line.origin.x - u.x * t, line.origin.y - u.y * t, line.origin.z - u.z * t),
        dir: u,
    })
}

/// The area-weighted mean radius about the canonical line `ax`, over
/// the facets that answer it (the fit's own `line` accumulation, about
/// a given line). This is the sagitta budget's scale: the gates read
/// their tolerances as a share of it.
///
/// The radius is the facet's distance FROM THE LINE, not from the
/// world origin: a common model or WCS translation moves the part and
/// its line together, and a radius read off the origin would scale the
/// sagitta budget with the translation, letting a wrong line pass far
/// from home (the review of PR #3674 - a 1 mm error defeated by
/// +10000 mm).
fn radius_about(data: &[Datum], ax: &Axis) -> Option<f64> {
    let u = ax.dir;
    let (mut area_ans, mut r_wsum) = (0.0, 0.0);
    for d in data {
        let k = d.n.cross(u);
        if k.dot(k) <= 1e-8 {
            continue;
        }
        let rel = Point3::new(d.p.x - ax.origin.x, d.p.y - ax.origin.y, d.p.z - ax.origin.z);
        let s = rel.dot(u);
        let cp = Point3::new(rel.x - u.x * s, rel.y - u.y * s, rel.z - u.z * s);
        let rr = cp.dot(cp).sqrt();
        if rr.is_finite() {
            r_wsum += rr * d.a;
        }
        area_ans += d.a;
    }
    (area_ans > 0.0 && r_wsum > 0.0).then(|| r_wsum / area_ans)
}

/// The refusal when the model's faces disagree with every stated
/// line: named, and worded by the free fit's own reading of the
/// model - never a silent fall back to that fit.
fn refused(facets: &[Triangle], lines: &[Stated]) -> GenError {
    match axis::fit_report(facets) {
        // A revolve placed off the stated line: say where the part
        // turns, and the two acts that fix it.
        Ok(f) => refused_fit(lines, &f),
        // No axis of revolution at all: the freeform's wording, with
        // the 4-axis case named (the radial drop is the coming slice).
        Err(_) => GenError::Invalid(format!(
            "the model's faces disagree with {}, and they share no rotation axis - the \
             model is not a shape of revolution, and the rotary kinds plan contact for a turned \
             surface. 4-axis work on a part clamped on A that is not turned (helical lobes, a \
             carving) is not supported yet (#2772); on a 5-axis machine, finish a freeform with \
             the 5-Axis kinds",
            named_lines(lines)
        )),
    }
}

/// The align-the-part refusal naming the part's own fitted axis - the
/// conflict detector's refusal too (the scoped judge): a genuinely
/// different fitted axis is named, never silently overridden.
fn refused_fit(lines: &[Stated], f: &Fit) -> GenError {
    GenError::Invalid(format!(
        "the model's faces disagree with {} - they turn about their own axis through \
         ({:.3}, {:.3}, {:.3}) along ({:.3}, {:.3}, {:.3}). Align the part on the stated \
         line, or move the work offset onto the part's axis",
        named_lines(lines),
        f.axis.origin.x,
        f.axis.origin.y,
        f.axis.origin.z,
        f.axis.dir.x,
        f.axis.dir.y,
        f.axis.dir.z
    ))
}

/// The stated lines as the refusal names them: one, or the list.
fn named_lines(lines: &[Stated]) -> String {
    let names: Vec<String> = lines.iter().map(|(n, _)| n.clone()).collect();
    if names.len() == 1 {
        format!("the stated rotary line ({})", names[0])
    } else {
        format!("the stated rotary lines ({})", names.join(", "))
    }
}

#[cfg(test)]
#[path = "axis_stated_tests.rs"]
mod tests;
