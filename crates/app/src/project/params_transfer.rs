//! The Transfer operation's file mirror (#4599 part b2, declared at v85): the hand-off's
//! numbers as plain keys (mm, rpm, degrees). No older file names the `transfer` tag; a v84
//! reader refuses a v85 file by its version before it could drop the operation.
//! Provenance: our own file format (`project/mod.rs`); the names are ours.

use serde::{Deserialize, Serialize};

use crate::operation::{OpParams, TransferOp};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TransferDto {
    pub to_setup: String,
    pub sync_rpm: f64,
    /// Absent: phase sync off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase_deg: Option<f64>,
    pub pickoff_z: f64,
    pub grip_length: f64,
    pub withdraw_z: f64,
    /// The optional steps of the sequence; absent is a step not taken.
    #[serde(default)]
    pub seat_check: bool,
    #[serde(default)]
    pub sever_check: bool,
    #[serde(default)]
    pub unload: bool,
}

impl TransferDto {
    pub(super) fn from_op(t: &TransferOp) -> Self {
        Self {
            to_setup: t.to_setup.clone(),
            sync_rpm: t.sync_rpm,
            phase_deg: t.phase_deg,
            pickoff_z: t.pickoff_z,
            grip_length: t.grip_length,
            withdraw_z: t.withdraw_z,
            seat_check: t.seat_check,
            sever_check: t.sever_check,
            unload: t.unload,
        }
    }

    pub(super) fn to_params(&self) -> OpParams {
        OpParams::Transfer(TransferOp {
            to_setup: self.to_setup.clone(),
            sync_rpm: self.sync_rpm,
            phase_deg: self.phase_deg,
            pickoff_z: self.pickoff_z,
            grip_length: self.grip_length,
            withdraw_z: self.withdraw_z,
            seat_check: self.seat_check,
            sever_check: self.sever_check,
            unload: self.unload,
        })
    }
}
