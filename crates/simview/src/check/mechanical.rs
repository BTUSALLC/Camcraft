//! The mechanical limits of `camcraft-sim check` (#3641): on a machine
//! file with a URDF model, each move is posed at its machine position
//! (work position + origin) and each driven joint must stay inside its
//! URDF `<limit>`. A move past a stop fails with its NC line; nothing is
//! clamped. The `.mch` travel stays the program limit ("machine limits");
//! this is the stop of the steel. A machine with no URDF model has no
//! mechanical limit, and this check prints nothing.
//! Provenance: the limit law of research #2593 (report, never clamp);
//! the `<limit lower upper>` element of the public URDF XML
//! specification; the limit report is `MachineModel::limit_findings`.

use camcraft_sim::machine_model::{BodySource, LimitFinding};

use super::frames::span;
use super::inputs::MachineFile;
use super::program::Program;
use super::report::Report;
use super::stock::samples;
use super::urdf;

const CHECK: &str = "mechanical limits";
/// The step between two poses along a move, mm.
const STEP: f64 = 2.0;

/// How far `f` is past its stop (mm or degrees).
fn excess(f: &LimitFinding) -> f64 {
    (f.lower - f.joint_value).max(f.joint_value - f.upper)
}

/// Judge each move of each section whose origin is given against the
/// URDF stops of `m`.
pub fn check(program: &Program, m: Option<&MachineFile>, report: &mut Report) {
    let Some(u) = m.and_then(|m| m.urdf.as_ref()) else { return };
    let (mut judged, mut found) = (0usize, 0usize);
    for s in &program.sections {
        let Some((first, last)) = span(&s.lines, &s.skip) else { continue };
        let Some(o) = s.origin else {
            report.not_judged(CHECK, &format!("lines {first}-{last}: no machine position is given for G{} (--wcs)", 53 + s.offset));
            continue;
        };
        for ((mv, line), skip) in s.moves.iter().zip(&s.lines).zip(&s.skip) {
            if *skip {
                continue;
            }
            judged += 1;
            // The worst finding of the move: the sample farthest past a stop.
            let mut worst: Option<(LimitFinding, [f64; 3])> = None;
            for p in samples(mv, STEP) {
                let at = [p.x + o[0], p.y + o[1], p.z + o[2]];
                let values: Vec<(&str, f64)> = u
                    .letters
                    .iter()
                    .map(|l| (l.as_str(), urdf::program_axis(l).and_then(|k| at.get(k).copied()).unwrap_or(0.0)))
                    .collect();
                let findings = match u.model.limit_findings(&values) {
                    Ok(f) => f,
                    Err(e) => return report.not_judged(CHECK, &format!("line {line}: {e}")),
                };
                for f in findings {
                    if worst.as_ref().is_none_or(|(w, _)| excess(&f) > excess(w)) {
                        worst = Some((f, at));
                    }
                }
            }
            if let Some((f, at)) = worst {
                found += 1;
                let what = f.to_string();
                let what = what.strip_prefix("machine model: ").unwrap_or(&what);
                report.fail(CHECK, &format!("line {line}: {what} (at machine X{:.3} Y{:.3} Z{:.3})", at[0], at[1], at[2]));
            }
        }
    }
    if judged > 0 && found == 0 {
        report.pass(CHECK, &format!("{judged} moves: each driven joint stays inside its URDF <limit> ({})", BodySource::Urdf.judged_on()));
    }
}
