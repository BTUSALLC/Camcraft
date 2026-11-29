//! The operation page: the Transfer kind's fields (#4599 b2) - the hand-off to another setup's
//! work spindle, all on the Machine tab (the kind cuts nothing, so it has no heights, passes or
//! feeds). Every value edits the page draft; Apply rides the command history
//! (EditOperationParams, undoable), whose door refuses a bad hand-off by name.
//!
//! Provenance: our own UI over our own transfer parameters (docs/decisions/4599-sub-spindle.md
//! 4.3); no vendor material or text.

use super::fields::*;
use camcraft_app::operation::TransferOp;

pub(super) fn fields(ui: &mut Ui, _world: &World, params: &mut OpParams, cx: &mut Cx<'_>) {
    let (u, tab) = (cx.u, cx.tab);
    let OpParams::Transfer(TransferOp {
        to_setup,
        sync_rpm,
        phase_deg,
        pickoff_z,
        grip_length,
        withdraw_z,
        seat_check,
        sever_check,
        unload,
    }) = params
    else {
        return;
    };
    if tab != super::op_tabs::SEC_MACHINE {
        return;
    }
    text_row(ui, "Hand to setup", to_setup, "transfer.to_setup", CTRL_W);
    hint(ui, "the stage-2 setup: it runs on the other work spindle and takes the part from this one");
    prop_row(ui, "Sync speed", |ui| num_unit_row(ui, sync_rpm, "rpm"));
    hint(ui, "both spindles turn at this speed while the part changes hands");
    auto_opt(ui, "C phase", "Off", phase_deg, "no phase sync", 0.0, |ui, v| num_unit(ui, v, "°"));
    hint(ui, "the angle the two C axes sync to before the clamp, from 0 up to 360; Off syncs the speed only");
    prop_row(ui, "Pick-off Z", |ui| num(ui, u, pickoff_z));
    prop_row(ui, "Grip length", |ui| num(ui, u, grip_length));
    prop_row(ui, "Withdraw Z", |ui| num(ui, u, withdraw_z));
    hint(ui, "the receiving spindle's Z where its chuck grips, how much of the part it grips, and its Z after it withdraws with the part");
    check_row(ui, "Seat check", seat_check);
    check_row(ui, "Sever check", sever_check);
    check_row(ui, "Unload to the part catcher", unload);
    hint(ui, "the optional steps: a push-off check that the part is seated, a torque-limited withdraw that proves the part is cut off, and the unload after the withdraw");
}
