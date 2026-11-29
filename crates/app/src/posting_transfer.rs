//! The Transfer operation in the posted stream (#4599 part b2): the part-transfer record at
//! the operation's place in the program, with the 1-based numbers of the two setups' work
//! spindles in the machine's list (`operation::transfer::stations`).
//!
//! Provenance: our own stream vocabulary (docs/CNC-INTERMEDIATE.md, `PART TRANSFER <from>
//! <to>` with its hand-off words, and `PART RELEASE`, #4599 part d).
//!
//! The section stays the stream's ordinary one. A transfer without a cut carries no move, and
//! the record stands before the section's end, as the parting operation's handoff does. A
//! transfer that owns its part-off cut (b3) carries the cut's moves, and the record stands
//! before the first of them: steps 1 to 4 of the sequence (sync, grip Z, clamp, seat check) come
//! before step 5, the cut. Part d: the record carries the transfer's numbers, and the release
//! record (steps 6 to 8: sever check, withdraw, unload) stands after the last motion record, just
//! before the section's end. Each section whose setup states its work spindle says so
//! (`PARAM WorkSpindle`), so the post can mirror the Z of a sub-spindle (decision 4.5).

use flecs_ecs::prelude::World;

use crate::operation::OpParams;
use crate::post::cnc::Record;
use crate::post::cnc_transfer::{HandOff, ReleaseRec};

/// The speed the transfer section turns at: the sync speed (`None` for every other kind).
#[must_use]
pub(super) fn rpm(params: &OpParams) -> Option<f64> {
    match params {
        OpParams::Transfer(t) => Some(t.sync_rpm),
        _ => None,
    }
}

/// Put the part-transfer record into a Transfer operation's section; other kinds pass.
///
/// # Errors
/// No machine on the op's setup, or a setup whose work spindle the machine does not list.
pub(super) fn insert(world: &World, name: &str, setup: Option<&str>, params: &OpParams, records: &mut Vec<Record>) -> Result<(), String> {
    let OpParams::Transfer(t) = params else {
        return Ok(());
    };
    let machine = crate::machine::of_setup(world, setup)
        .1
        .ok_or_else(|| format!("{name}: a transfer needs a machine with two work spindles; its setup has no machine mounted"))?;
    let (from, to) = crate::operation::transfer::stations(world, name, setup, t, &machine)?;

    // b3: with a cut, the receiving spindle grips before the blade moves - the record stands
    // before the section's first motion record. Without one, before the section's end (b2).
    let at = if t.part_off.is_some() {
        records.iter().position(|r| matches!(r, Record::Move(_))).unwrap_or_else(|| section_end(records))
    } else {
        section_end(records)
    };
    let hand = HandOff {
        sync_rpm: t.sync_rpm,
        phase_deg: t.phase_deg,
        pickoff_z: t.pickoff_z,
        grip: t.grip_length,
        seat_check: t.seat_check,
    };
    records.insert(at, Record::Transfer { from, to, hand: Some(hand) });
    let release = ReleaseRec { from, to, withdraw_z: t.withdraw_z, sever_check: t.sever_check, unload: t.unload };
    let end = section_end(records);
    records.insert(end, Record::Release(release));
    Ok(())
}

/// The index of the section's end record (the stream's end when it has none).
fn section_end(records: &[Record]) -> usize {
    records.iter().rposition(|r| matches!(r, Record::Section { begin: false })).unwrap_or(records.len())
}

/// Name the section's work spindle when its setup states one (`PARAM WorkSpindle <id>`, before
/// the section opens). A setup that states none writes nothing: its stream is the one it was.
pub(super) fn work_spindle(world: &World, setup: Option<&str>, records: &mut Vec<Record>) {
    let Some(id) = crate::setup_spindle::of(world, setup) else {
        return;
    };
    let at = records.iter().position(|r| matches!(r, Record::Section { begin: true })).unwrap_or(0);
    records.insert(at, Record::Param { name: "WorkSpindle".into(), value: serde_json::json!(id) });
}
