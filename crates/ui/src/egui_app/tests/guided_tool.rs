//! Structural tests for CamCraft's New tool guide (#4567).
//! Gate map: covers ui::egui_app::guided_tool, ui::egui_app::layout::guide, ui::state.

use super::*;
use crate::egui_app::tool_library_dialog::list_header::{GUIDED, NEW};
use crate::state::guided_tool::GuidedTool;
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

type H = Harness<'static, ShellUi>;

fn open() -> H {
    let mut h = shell_harness();
    // Keep the library's own document row out of the source picker queries.
    h.state_mut().state.tool_search = "no matching tool".into();
    h.run_steps(2);
    click(&mut h, "Tools");
    assert!(
        !h.get_by_role_and_label(Role::Button, NEW)
            .accesskit_node()
            .is_disabled()
    );
    click(&mut h, GUIDED);
    h
}

fn click(h: &mut H, label: &str) {
    h.get_by_role_and_label(Role::Button, label)
        .click_accesskit();
    h.run_steps(3);
}

fn source(h: &mut H, choice: &str, field: &str, name: &str) {
    h.get_by_role_and_label(Role::RadioButton, choice).click();
    h.run_steps(2);
    assert!(
        h.get_by_role_and_label(Role::Button, "Next")
            .accesskit_node()
            .is_disabled()
    );
    pick(h, field, name);
    click(h, "Next");
}

fn pick(h: &mut H, field: &str, name: &str) {
    h.get_by_role_and_label(Role::ComboBox, field).click();
    h.run();
    h.get_by_role_and_label(Role::Button, name).click();
    h.run_steps(3);
}

fn draft(h: &mut H) -> &mut GuidedTool {
    h.state_mut()
        .state
        .guided_tool
        .as_mut()
        .expect("guide is open")
}

#[test]
fn guided_empty_start_keeps_edits_on_back_and_cancel_writes_nothing() {
    let mut h = open();
    let state = &h.state().state;
    let (done, names) = (state.history.done_len(), state.tool_names());
    assert!(h.get_by_label("Step 1 of 4: Starting point").is_focused());
    assert!(
        h.get_by_role_and_label(Role::Button, "Back")
            .accesskit_node()
            .is_disabled()
    );

    h.get_by_role_and_label(Role::Button, "Next").focus();
    h.run();
    h.key_press(egui::Key::Space);
    h.run_steps(3);
    assert!(h.get_by_label("Step 2 of 4: Cutter geometry").is_focused());
    assert!(h.query_by_label("Advanced cutter geometry").is_some());
    draft(&mut h).draft.name = "Cancel this tool".into();
    click(&mut h, "Back");
    click(&mut h, "Next");
    assert_eq!(draft(&mut h).draft.name, "Cancel this tool");
    click(&mut h, "Cancel");

    let state = &h.state().state;
    assert!(state.guided_tool.is_none());
    assert_eq!(state.tool_names(), names);
    assert_eq!(state.history.done_len(), done);
    click(&mut h, NEW);
    assert!(h.state().state.new_tool_form);
}

#[test]
fn guided_catalog_start_adds_a_new_tool_and_keeps_the_catalog() {
    let mut h = open();
    let catalog = camcraft_app::tools::catalog();
    let catalog_name = "EM-0400-2FL";
    source(
        &mut h,
        "Start from a catalog tool",
        "Catalog tool",
        catalog_name,
    );
    assert_eq!(draft(&mut h).draft.diameter, 4.0);
    draft(&mut h).draft.name = "Catalog guide test".into();
    draft(&mut h).draft.diameter = 3.5;
    click(&mut h, "Next");
    click(&mut h, "Next");
    click(&mut h, "Finish");
    let state = &h.state().state;
    assert!(state.guided_tool.is_none());
    let entity = model::find_by_name(&state.world, "Catalog guide test").expect("new tool");
    assert_eq!(
        model::tool_of(&state.world, &entity)
            .expect("definition")
            .diameter,
        3.5
    );
    assert!(model::find_by_name(&state.world, catalog_name).is_none());
    assert_eq!(camcraft_app::tools::catalog(), catalog);
}

#[test]
fn guided_document_copy_finishes_holder_and_cutting_data_in_one_undo_step() {
    let mut h = open();
    let source_name = "EM-0600-4FL";
    let state = &h.state().state;
    let source_entity = model::find_by_name(&state.world, source_name).expect("source tool");
    let original = model::tool_of(&state.world, &source_entity).expect("source definition");
    let done = state.history.done_len();
    source(&mut h, "Copy a document tool", "Document tool", source_name);
    assert_eq!(draft(&mut h).draft.diameter, original.diameter);
    draft(&mut h).draft.name = "Document guide test".into();
    click(&mut h, "Next");
    pick(&mut h, "Holder", "BT30 ER20");
    for label in ["Stick-out", "Gauge length"] {
        assert!(
            h.query_by_label(label).is_some(),
            "the holder step shows {label}"
        );
    }
    assert!(h.query_all_by_label_contains("Fits:").next().is_some());
    let checks = draft(&mut h).review_checks;
    h.run_steps(3);
    assert_eq!(
        draft(&mut h).review_checks,
        checks,
        "a still frame reuses the assembly check"
    );
    draft(&mut h).draft.shank_d += 0.5;
    h.run_steps(3);
    assert_eq!(
        draft(&mut h).review_checks,
        checks + 1,
        "a different shank is checked again"
    );
    click(&mut h, "Next");
    assert!(
        h.query_by_label("Document tool library (Untitled)")
            .is_some()
    );
    h.get_by_label("Cutting data (optional)").click();
    h.run_steps(3);
    click(&mut h, "Add material row");
    let cutting_len = draft(&mut h).draft.cutting.len();
    assert!(cutting_len > original.cutting.len());
    click(&mut h, "Finish");
    let state = &h.state().state;
    let entity = model::find_by_name(&state.world, "Document guide test").expect("new tool");
    let body = camcraft_app::tool_body::body_of(&state.world, &entity).expect("landed holder");
    assert_eq!(body.library.expect("library reference").entry, "BT30 ER20");
    assert_eq!(
        model::tool_of(&state.world, &entity)
            .expect("definition")
            .cutting
            .len(),
        cutting_len
    );
    assert_eq!(state.history.done_len(), done + 1);
    h.state_mut().state.pending.push_back(CommandKind::Undo);
    h.run_steps(3);
    let state = &h.state().state;
    assert!(model::find_by_name(&state.world, "Document guide test").is_none());
    assert_eq!(model::tool_of(&state.world, &source_entity), Some(original));
    assert_eq!(state.history.done_len(), done);
}

#[test]
fn guided_review_refusal_disables_finish_and_keeps_the_document() {
    let mut h = open();
    let done = h.state().state.history.done_len();
    click(&mut h, "Next");
    draft(&mut h).draft.diameter = 0.0;
    click(&mut h, "Next");
    click(&mut h, "Next");
    assert!(
        h.get_by_role_and_label(Role::Button, "Finish")
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        h.query_all_by_label_contains("diameter 0 mm")
            .next()
            .is_some()
    );
    assert_eq!(h.state().state.history.done_len(), done);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.state().state.guided_tool.is_none());
    assert_eq!(h.state().state.history.done_len(), done);
}
