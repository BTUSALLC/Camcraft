//! The axis-to-joint map of a URDF machine model (#3640): the driven
//! joint of each machine-file axis, the URDF mechanical limit of each,
//! and a named note where a URDF `<limit>` disagrees with the
//! machine-file travel (the travel stays the program limit).
//!
//! Provenance: the joint-map and limit contract of research #2593; the
//! `<limit>` element of the public URDF XML specification.

use super::doc::{UrdfDoc, UrdfJoint, UrdfJointType};
use super::tree::Node;
use super::{AxisKind, UrdfAxis, UrdfLoadSpec, LIMIT_TOLERANCE, MM_PER_M};
use crate::machine_model::pose::Drive;
use crate::machine_model::limits::shown;
use crate::machine_model::MechanicalLimit;

fn err(why: String) -> String {
    format!("machine model: URDF {why}")
}

/// The index in [`UrdfDoc::joints`] of the joint of each axis, in axis order.
pub(super) fn joints(spec: &UrdfLoadSpec, doc: &UrdfDoc) -> Result<Vec<usize>, String> {
    let mut out = Vec::with_capacity(spec.axes.len());
    for a in &spec.axes {
        let letter = &a.letter;
        let Some(name) = a.joint.as_deref() else {
            return Err(err(format!("axis {letter}: no URDF joint is mapped to the driven axis")));
        };
        let Some(j) = doc.joints.iter().position(|j| j.name == name) else {
            return Err(err(format!("axis {letter}: joint {name} is not a <joint> of the file")));
        };
        out.push(j);
    }
    Ok(out)
}

/// The `(lower, upper)` stop of joint `j` in mm or degrees; `None` on a
/// joint with no stop (continuous) or no stated `<limit>`.
fn stop(j: &UrdfJoint) -> Option<(f64, f64)> {
    let l = j.limit?;
    match j.kind {
        UrdfJointType::Prismatic => Some((l.lower * MM_PER_M, l.upper * MM_PER_M)),
        UrdfJointType::Revolute => Some((l.lower.to_degrees(), l.upper.to_degrees())),
        _ => None,
    }
}

/// The note of a `<limit>` that disagrees with the machine-file travel of
/// `a`, or `None` when they agree. A rotary travel is compared as joint
/// values (`zero + sign * travel`); a linear travel by its span only, as
/// the machine-file travel is a program stroke that does not know the
/// work offset (research #2593).
fn disagreement(a: &UrdfAxis, joint: &str, (lower, upper): (f64, f64)) -> Option<String> {
    let (lo, hi) = a.travel?;
    let head = format!("machine model: axis {} (URDF joint {joint})", a.letter);
    let tail = "the machine-file travel stays the program limit";
    match a.kind {
        AxisKind::Linear => {
            let (urdf, mch) = (upper - lower, hi - lo);
            ((urdf - mch).abs() > LIMIT_TOLERANCE).then(|| {
                let (urdf, mch) = (shown(urdf), shown(mch));
                format!("{head}: the URDF <limit> span {urdf} mm disagrees with the machine-file travel span {mch} mm; {tail}")
            })
        }
        AxisKind::Rotary => {
            let (p, q) = (a.zero + a.sign * lo, a.zero + a.sign * hi);
            let (jlo, jhi) = (p.min(q), p.max(q));
            ((jlo - lower).abs() > LIMIT_TOLERANCE || (jhi - upper).abs() > LIMIT_TOLERANCE).then(|| {
                let [lower, upper, lo, hi, jlo, jhi] = [lower, upper, lo, hi, jlo, jhi].map(shown);
                format!(
                    "{head}: the URDF <limit> {lower}..{upper} deg disagrees with the machine-file travel {lo}..{hi} deg \
                     (joint values {jlo}..{jhi} deg); {tail}"
                )
            })
        }
    }
}

/// The drive and the mechanical stop of each axis, and a note for each
/// `<limit>` that disagrees with the machine-file travel.
pub(super) fn drives(
    spec: &UrdfLoadSpec,
    doc: &UrdfDoc,
    joints: &[usize],
    nodes: &[Node],
    notes: &mut Vec<String>,
) -> Result<(Vec<Drive>, Vec<MechanicalLimit>), String> {
    let mut drives = Vec::with_capacity(joints.len());
    let mut limits = Vec::new();
    for (a, &j) in spec.axes.iter().zip(joints) {
        let joint = doc.joints.get(j).ok_or_else(|| err(format!("axis {}: no joint {j}", a.letter)))?;
        let part = nodes.iter().position(|n| n.joint == Some(j)).ok_or_else(|| {
            err(format!("axis {}: joint {} does not join a link to the tree", a.letter, joint.name))
        })?;
        drives.push(Drive { letter: a.letter.clone(), part, sign: a.sign, zero: a.zero });
        if let Some((lower, upper)) = stop(joint) {
            notes.extend(disagreement(a, &joint.name, (lower, upper)));
            limits.push(MechanicalLimit { axis: a.letter.clone(), joint: joint.name.clone(), kind: a.kind, lower, upper, part });
        }
    }
    Ok((drives, limits))
}
