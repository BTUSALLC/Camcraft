//! The AC trunnion's posted motion (#1969): what a table-table AC
//! trunnion whose control has no RTCP must reach for one operation,
//! read off the post's own solution of the path - never off the tool
//! axis's canonical `[A, B, 0]` letters, which name a B this machine
//! does not have, nor off the tool tip alone, which the pivot swing
//! moves away from the machine's X, Y and Z.
//!
//! The laws:
//! - **Who.** A machine whose control states `rtcp: false` and whose
//!   work-turning rotaries nest as one chain (C riding on A,
//!   `kinematics::chain`). Every other machine keeps the canonical
//!   letters and the tip's travel, word for word (a controller-RTCP
//!   head, a 4th axis, 3 axes).
//! - **Which solution.** The chain's own solve, posted as the post runs
//!   the section (`fixture_turning::chain_posting`): a simultaneous section as
//!   the non-RTCP AC trunnion pass solves it, from where the section
//!   before it left the machine; any other section solved fresh, as the
//!   3+2 post stands it.
//! - **The rotaries.** A section the solver cannot run (an A outside its
//!   travel at every turn of C, an axis the cradle cannot reach) is
//!   refused with the solver's reason and the path move it stops at.
//!   Otherwise the pose is the solved A and C, judged by the solver
//!   against their travels; the canonical letters are not judged.
//! - **Off the world origin.** The pass solves the record's world X, Y
//!   and Z, so a simultaneous section whose work offset is not at the
//!   world origin cannot be matched to the posted motion: it is refused
//!   by name (`fixture::off_origin`), never judged as reachable.
//! - **The slides.** A simultaneous section posts the solved X, Y and Z
//!   (program coordinates, as the pass's own travel check reads them),
//!   so each solved pose is judged against the X, Y and Z travel. A
//!   section posted fresh keeps the tip's travel check: the 3+2 post
//!   writes the tip in its tilted work plane.
//! - **Speeds.** The pass fits each simultaneous move's inverse-time
//!   feed to the stated axis speeds (`AxisSpeedLimits`, G93), so the
//!   posted motion never asks an axis for more; the gate keeps the
//!   linear feed ceiling it had and adds no rotary speed refusal.
//!
//! Provenance: rigid motion about fixed lines; our own `.mch` grammar
//! and post (`post::trunnion_ik`). Our own design otherwise.

use super::{say, Judged, Machine, MachineCheck};
use crate::cl::Toolpath;
use crate::fixture_chain::{chain_of, ChainRead, Posting};

/// Judge `path` of the operation `op` (named `name`) on an AC trunnion
/// with no RTCP. Returns what was judged here, so that
/// [`MachineCheck::check_path_with`] leaves it out; nothing on any other
/// machine.
pub(crate) fn judge(
    out: &mut MachineCheck,
    world: &flecs_ecs::prelude::World,
    name: &str,
    entity: &flecs_ecs::prelude::Entity,
    op: &crate::schema::Operation,
    path: &Toolpath,
    machine: &Machine,
    wcs: [f64; 3],
) -> Judged {
    if machine.controller_rtcp != Some(false) {
        return Judged::default();
    }
    let ChainRead::Chain(cm) = chain_of(machine) else { return Judged::default() };
    let posting = match crate::fixture_turning::chain_posting(world, Some(entity), op, path, machine, &cm) {
        Ok(posting) => posting,
        Err(why) => {
            say(out, format!("{name}: {why}"));
            return Judged { travel: false, pose: true };
        }
    };
    // The pass solves the record's world X, Y and Z; with the work offset
    // anywhere but the world origin the solve here cannot be matched to
    // what it posts, so the section is refused by name, never judged.
    if let Some(why) = crate::fixture::off_origin(posting, wcs) {
        say(out, format!("{name}: {why}"));
        return Judged { travel: false, pose: true };
    }
    let simultaneous = matches!(posting, Posting::Simultaneous { .. });
    let solved = match cm.solve(path, wcs, posting) {
        Ok(solved) => solved,
        Err(r) => {
            let at = r.at.map_or(String::new(), |i| format!("move {i}: "));
            say(out, format!("{name}: {at}the trunnion cannot run it: {}", r.why));
            return Judged { travel: false, pose: true };
        }
    };
    if simultaneous {
        slides(out, name, machine, &solved);
    }
    Judged { travel: simultaneous, pose: true }
}

/// Each solved pose against the X, Y and Z travel, as the pass reads it.
fn slides(out: &mut MachineCheck, name: &str, machine: &Machine, solved: &[(usize, camcraft_post::kinematics::SolvedMove)]) {
    const TOL: f64 = 1e-6;
    let travel = ["X", "Y", "Z"].map(|n| machine.axes.iter().find(|a| !a.rotary && a.name == n).and_then(|a| a.travel));
    let poses = solved.first().map(|(i, s)| (*i, &s.from)).into_iter().chain(solved.iter().map(|(i, s)| (*i, &s.to)));
    let mut said = [false; 3];
    for (i, pose) in poses {
        for (k, axis) in ["X", "Y", "Z"].iter().enumerate() {
            let Some((lo, hi)) = travel[k] else { continue };
            let at = pose.xyz[k];
            if said[k] || (at >= lo - TOL && at <= hi + TOL) {
                continue;
            }
            said[k] = true;
            say(
                out,
                format!(
                    "{name}: move {i}: the solved pose (X {:.4} Y {:.4} Z {:.4} A {:.4} C {:.4}) puts {axis} at {at:.4} mm in program coordinates, outside the {axis} travel [{lo}, {hi}]",
                    pose.xyz[0], pose.xyz[1], pose.xyz[2], pose.a_deg, pose.c_deg
                ),
            );
        }
    }
}
