//! Post a simultaneous 5-axis section on a non-RTCP AC table-table
//! machine (#3590): the shared IK solver turns each tool tip and tool axis
//! into pre-compensated machine `X Y Z A C`, and the shared `G93` solver
//! gives each feed block its inverse-time `F`.
//! Provenance: the clean-room XYZAC trunnion model of `crate::kinematics`
//! and the RS-274 inverse-time feed of `post::g93`; no vendor material
//! consulted.
//!
//! The pass runs only when all three hold: the machine states
//! `controller.rtcp: false`, the section states `PARAM SectionMode
//! "simultaneous 5-axis"`, and the script declares
//! `trunnionInverseKinematics = true`. Every other stream comes back
//! untouched. Inside the pass, the stream's A/B/C angles are read as the
//! part-frame tool axis (`cl::angles_to_axis`); a zero-motion duplicate is
//! dropped; a solved pose outside the stated linear travel, an arc, a canned cycle, cutter compensation or a probing,
//! threading, torch or jet record is refused by name, never guessed.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::cnc::{MoveRec, Record};
use super::js::Script;
use super::js_host::is_true;
use super::section_mode::read_section_mode;
use super::trunnion_config::{ac_trunnion, machine_of, TrunnionOverrides};
use super::wcs_rotate::chunk_bounds;
use super::PostError;
use crate::cl::angles_to_axis;
use crate::kinematics::{
    solve_g93_solved_moves, solve_path, G93Decision, G93Options, PathMove, PathOptions, SolvedMove,
};
use crate::machine::Machine;

/// The script property of a block's inverse-time feed (min^-1); `null`
/// on a rapid and on the first positioning block of a section.
pub const INVERSE_TIME_FEED: &str = "InverseTimeFeed";

/// The script manifest flag that opts in.
pub const MANIFEST: &str = "trunnionInverseKinematics";

/// Extra script properties for each returned record (same index).
pub type Extra = Vec<Option<BTreeMap<String, Value>>>;

/// Run the pass. Returns the records and their extra properties; the
/// extras are empty when the pass does not run.
pub fn apply(records: Vec<Record>, mch: &Value, script: &mut Script) -> Result<(Vec<Record>, Extra), PostError> {
    if mch.pointer("/controller/rtcp") != Some(&Value::Bool(false)) {
        return Ok((records, Vec::new()));
    }
    let spans = chunk_bounds(&records);
    let mut simultaneous = Vec::with_capacity(spans.len());
    for &(a, b) in &spans {
        let mode = read_section_mode(records.get(a..b).unwrap_or(&[])).map_err(|e| PostError::Refused(e.to_string()))?;
        simultaneous.push(mode.is_some_and(|m| m.is_simultaneous()));
    }
    if !simultaneous.iter().any(|s| *s) {
        return Ok((records, Vec::new()));
    }
    let src = format!("typeof {MANIFEST} !== 'undefined' && {MANIFEST} === true");
    if !is_true(&script.eval_src(&src)?) {
        return Ok((records, Vec::new()));
    }
    let machine = machine_of(mch).map_err(PostError::Refused)?;
    let mut out = Vec::with_capacity(records.len());
    let mut extra = Vec::with_capacity(records.len());
    for (&(a, b), sim) in spans.iter().zip(simultaneous) {
        let chunk = records.get(a..b).unwrap_or(&[]);
        if sim {
            section(chunk, &machine, &mut out, &mut extra)?;
        } else {
            out.extend(chunk.iter().cloned());
            extra.resize(out.len(), None);
        }
    }
    Ok((out, extra))
}

/// Add record `i`'s extra properties, if the pass gave it any.
pub fn extend(p: &mut BTreeMap<String, Value>, extra: &Extra, i: usize) {
    if let Some(Some(e)) = extra.get(i) {
        p.extend(e.clone());
    }
}

/// Each solved pose must be inside the stated linear travel. The travel is
/// in machine coordinates, so the check reads `xyz + work_datum`. A straight
/// machine move between two poses in the travel box stays in that box, so
/// the end points are sufficient. An axis that states no travel is not
/// checked.
fn within_travel(machine: &Machine, datum: [f64; 3], solved: &[SolvedMove]) -> Result<(), String> {
    const TOL: f64 = 1e-6;
    let travel = ["X", "Y", "Z"].map(|n| machine.axes.iter().find(|a| !a.rotary && a.name == n).and_then(|a| a.travel));
    let poses = solved.first().map(|s| &s.from).into_iter().chain(solved.iter().map(|s| &s.to));
    for (n, pose) in poses.enumerate() {
        for (k, name) in ["X", "Y", "Z"].iter().enumerate() {
            let Some((lo, hi)) = travel[k] else { continue };
            let at = pose.xyz[k] + datum[k];
            if !(at >= lo - TOL && at <= hi + TOL) {
                return Err(format!(
                    "solved pose {n} (X {:.4} Y {:.4} Z {:.4} A {:.4} C {:.4}) puts {name} at {at:.4} mm in machine coordinates, outside the {name} travel [{lo}, {hi}] - the part does not fit this trunnion at this datum",
                    pose.xyz[0], pose.xyz[1], pose.xyz[2], pose.a_deg, pose.c_deg
                ));
            }
        }
    }
    Ok(())
}

fn same(a:([f64; 3], [f64; 3]), b: ([f64; 3], [f64; 3])) -> bool {
    let near = |p: [f64; 3], q: [f64; 3], tol: f64| p.iter().zip(q).all(|(x, y)| (x - y).abs() <= tol);
    near(a.0, b.0, 1e-9) && near(a.1, b.1, 1e-12)
}

/// What a record that the pass cannot post is, by name.
fn foreign(r: &Record) -> Option<&'static str> {
    Some(match r {
        Record::Cycle(_) => "a canned cycle",
        Record::Comp { side: Some(_), .. } => "cutter compensation",
        Record::Touch(_) | Record::Found(_) | Record::Retreat(_) | Record::Guard(_) | Record::Probe { .. } => {
            "a probing record"
        }
        Record::Thread(_) => "a threading record",
        Record::Plasma(_) | Record::Torch(_) => "a torch record",
        Record::Waterjet(_) | Record::Jet(_) => "a jet record",
        _ => return None,
    })
}

fn section(chunk: &[Record], machine: &Machine, out: &mut Vec<Record>, extra: &mut Extra) -> Result<(), PostError> {
    let op = chunk.iter().find_map(|r| match r {
        Record::Param { name, value } if name == "OperationName" => value.as_str(),
        _ => None,
    });
    let who = format!("operation {}", op.unwrap_or("(unnamed)"));
    let refuse = |why: String| PostError::Refused(format!("{who}: {why}"));
    let mut ov = TrunnionOverrides::default();
    let mut path = Vec::new();
    // For each record of the chunk: the index of its path move, if any.
    let mut slot = vec![None; chunk.len()];
    let mut prev: Option<([f64; 3], [f64; 3])> = None;
    let mut ordinal = 0usize;
    for (k, r) in chunk.iter().enumerate() {
        if let Record::Param { name, value } = r {
            ov.read(name, value).map_err(refuse)?;
        }
        if let Some(what) = foreign(r) {
            return Err(refuse(format!(
                "{what} in a simultaneous 5-axis section is not posted by the non-RTCP AC trunnion pass"
            )));
        }
        let Record::Move(m) = r else { continue };
        ordinal += 1;
        if m.center.is_some() {
            return Err(refuse(format!(
                "move {ordinal} of the simultaneous 5-axis section is an arc; the non-RTCP AC trunnion pass takes straight moves only - linearize the arc or post with RTCP"
            )));
        }
        let axis = angles_to_axis(m.abc.unwrap_or([0.0; 3]))
            .ok_or_else(|| refuse(format!("move {ordinal} states a non-finite tool axis")))?;
        let now = ([m.x, m.y, m.z], axis);
        let from = match prev {
            Some(p) if same(p, now) => continue,
            Some(p) => p,
            None => now,
        };
        if let Some(s) = slot.get_mut(k) {
            *s = Some(path.len());
        }
        path.push(PathMove {
            kind: m.kind,
            from_tip: from.0,
            to_tip: now.0,
            from_axis: from.1,
            to_axis: now.1,
            feed: m.feed,
            safe_retract: false,
        });
        prev = Some(now);
    }
    let (cfg, limits) = ac_trunnion(machine, &ov).map_err(refuse)?;
    let solved = solve_path(&cfg, &path, &PathOptions::default()).map_err(|e| refuse(e.to_string()))?;
    within_travel(machine, cfg.work_datum, &solved).map_err(refuse)?;
    let feeds = solve_g93_solved_moves(&solved, &limits, &G93Options::default()).map_err(|e| refuse(e.to_string()))?;
    let mut segs = solved.iter().zip(feeds).peekable();
    for (k, r) in chunk.iter().enumerate() {
        let Record::Move(m) = r else {
            out.push(r.clone());
            extra.push(None);
            continue;
        };
        // A zero-motion duplicate has no path move: it is not posted.
        let Some(j) = slot.get(k).copied().flatten() else { continue };
        while let Some((seg, (_, decision))) = segs.next_if(|(s, _)| s.source_index == j) {
            let f = match decision {
                G93Decision::Feed(t) => json!(t.f_inv_min),
                G93Decision::Rapid => Value::Null,
                // Zero motion: kept only as the section's first positioning block.
                G93Decision::Skip if j == 0 => Value::Null,
                G93Decision::Skip => continue,
            };
            out.push(Record::Move(MoveRec {
                x: seg.to.xyz[0],
                y: seg.to.xyz[1],
                z: seg.to.xyz[2],
                abc: Some([seg.to.a_deg, 0.0, seg.to.c_deg]),
                ..m.clone()
            }));
            extra.push(Some(BTreeMap::from([(INVERSE_TIME_FEED.to_owned(), f)])));
        }
    }
    Ok(())
}
