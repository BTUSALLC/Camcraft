//! The Transfer operation in the posted stream (#4599 part b2): the part-transfer record at
//! the operation's place in the program, with the 1-based numbers of the two setups' work
//! spindles in the machine's list (`operation::transfer::stations`).
//!
//! Provenance: our own stream vocabulary (docs/CNC-INTERMEDIATE.md, `PART TRANSFER <from>
//! <to>`); the record and its script hook are unchanged (#4599 part d writes the dialect words).
//!
//! The section stays the stream's ordinary one: it carries no move, and the record stands
//! before the section's end, as the parting operation's handoff does.

use flecs_ecs::prelude::World;

use crate::operation::OpParams;
use crate::post::cnc::Record;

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
    let at = records
        .iter()
        .rposition(|r| matches!(r, Record::Section { begin: false }))
        .unwrap_or(records.len());
    records.insert(at, Record::Transfer { from, to });
    Ok(())
}
