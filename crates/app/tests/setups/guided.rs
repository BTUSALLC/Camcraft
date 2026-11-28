//! #4568: guided creation has the existing setup editor's effects in one undo step.
//! Provenance: our own setup command tests and project-file contract.

use super::{
    CreateSetup, History, Location, Point3, STOCK_NAME, SetWcsOrigin, StockShape, World, add_tool,
    at, box_stock, create_face, model, new_world, op_setup, setup, status,
};
use camcraft_app::commands::setup::guide::{SetupGuideBlock, SetupGuideDraft};
use camcraft_app::commands::{CommandError, SetSetupMachine, SetStock};
use camcraft_app::geometry::quat_from_yaw;
use camcraft_app::machine::library::MachineSource;
use camcraft_app::operation::OpStatus;
use camcraft_app::posting;
use camcraft_app::project::save_text;
use camcraft_app::setup_mount::document_machine;

fn guided_changes() -> SetupGuideDraft {
    SetupGuideDraft {
        machine: Some(MachineSource::Builtin("VMC 3-axis")),
        block: Some(SetupGuideBlock {
            size: [60.0, 60.0, 20.0],
            location: at(3.0, 4.0, 0.0),
        }),
        origin: Some(Point3::new(3.0, 4.0, 20.0)),
        ..Default::default()
    }
}

fn legacy_world() -> (World, History) {
    let world = new_world();
    let mut history = History::default();
    box_stock(&world, &mut history, 40.0, 40.0, 10.0);
    let pose = Location {
        rot: quat_from_yaw(0.7),
        ..at(1.0, 2.0, 10.0)
    };
    history.execute(&world, SetWcsOrigin::new(&world, pose).expect("legacy WCS"));
    (world, history)
}

#[test]
fn guided_later_setup_matches_the_existing_editor_and_replays_as_one_step() {
    let (world, mut history) = legacy_world();
    let (editor, mut editor_history) = legacy_world();
    for (w, h) in [(&world, &mut history), (&editor, &mut editor_history)] {
        h.execute(w, CreateSetup::new(w, None, None).expect("first setup"));
        // A stale raw cursor resolves to the first setup, but must be
        // restored as stored after undo.
        setup::set_active(w, Some("Missing".into()));
    }
    let before = save_text(&world).expect("before");
    let old_depth = history.done_len();
    let draft = guided_changes();
    assert_eq!(
        draft.finish(&world, &mut history).expect("Finish"),
        "Setup2"
    );
    assert_eq!(history.done_len(), old_depth + 1);
    assert_eq!(document_machine(&world), document_machine(&editor));

    editor_history.execute(
        &editor,
        CreateSetup::new(&editor, None, None).expect("second setup"),
    );
    editor_history.execute(
        &editor,
        SetSetupMachine::from_catalogue(&editor, "Setup2", &MachineSource::Builtin("VMC 3-axis"))
            .expect("setup-only mount"),
    );
    editor_history.execute(
        &editor,
        SetStock::new(
            &editor,
            StockShape::Box {
                dx: 60.0,
                dy: 60.0,
                dz: 20.0,
            },
            at(3.0, 4.0, 0.0),
        )
        .expect("private stock"),
    );
    editor_history.execute(
        &editor,
        SetWcsOrigin::for_setup(&editor, Some("Setup2"), at(3.0, 4.0, 20.0)).expect("private WCS"),
    );
    let after = save_text(&world).expect("after");
    assert_eq!(after, save_text(&editor).expect("existing editor"));
    assert!(history.undo(&world));
    assert_eq!(setup::stored_active(&world).as_deref(), Some("Missing"));
    assert_eq!(save_text(&world).expect("undo"), before);
    assert!(history.redo(&world));
    assert_eq!(save_text(&world).expect("redo"), after);

    for (w, h) in [(&world, &mut history), (&editor, &mut editor_history)] {
        add_tool(w, h, "EM-0400-2FL");
        create_face(w, h, "Face", 19.5);
    }
    assert_eq!(
        save_text(&world).expect("guided path"),
        save_text(&editor).expect("editor path")
    );
    assert_eq!(
        posting::stream_records(&world).expect("guided post input"),
        posting::stream_records(&editor).expect("editor post input"),
    );
}

#[test]
fn guided_first_setup_preserves_legacy_furniture_and_unassigned_operation_by_default() {
    let (world, mut history) = legacy_world();
    box_stock(&world, &mut history, 60.0, 60.0, 20.0);
    add_tool(&world, &mut history, "EM-0400-2FL");
    create_face(&world, &mut history, "Face1", 19.5);
    let stock = setup::stock_entity(&world, None).expect("stock");
    let wcs = setup::wcs_entity(&world, None).expect("WCS");
    let before = save_text(&world).expect("before");
    assert_eq!(status(&world, "Face1"), OpStatus::Ok);

    let draft = SetupGuideDraft::default();
    assert_eq!(draft.validate(&world).expect("preview"), "Setup1");
    assert_eq!(
        save_text(&world).expect("preview left document alone"),
        before
    );
    draft.finish(&world, &mut history).expect("Finish");
    assert_eq!(setup::stock_entity(&world, Some("Setup1")), Some(stock));
    assert_eq!(setup::wcs_entity(&world, Some("Setup1")), Some(wcs));
    assert_eq!(op_setup(&world, "Face1"), None);
    assert_eq!(status(&world, "Face1"), OpStatus::Ok);
    assert!(history.undo(&world));
    assert_eq!(save_text(&world).expect("undo"), before);
}

#[test]
fn guided_first_setup_edits_legacy_entities_in_place_only_after_confirmation() {
    let (world, mut history) = legacy_world();
    box_stock(&world, &mut history, 60.0, 60.0, 20.0);
    add_tool(&world, &mut history, "EM-0400-2FL");
    create_face(&world, &mut history, "Face1", 19.5);
    let stock = model::find_by_name(&world, STOCK_NAME).expect("legacy stock");
    let wcs = model::find_by_name(&world, "G54").expect("legacy WCS");
    let orientation = model::transform_of(&world, &wcs).expect("placement").rot;
    let stock_signature = model::geometry_signature(&world, &stock);
    let before = save_text(&world).expect("before");
    let mut draft = guided_changes();
    let refusal = draft
        .finish(&world, &mut history)
        .expect_err("confirmation first");
    assert!(refusal.to_string().contains("unassigned operations"));
    assert_eq!(save_text(&world).expect("refusal"), before);

    draft.confirm_unassigned_operations = true;
    draft.block.as_mut().expect("block").size[2] = 21.0;
    draft
        .finish(&world, &mut history)
        .expect("confirmed Finish");
    assert_eq!(setup::stock_entity(&world, Some("Setup1")), Some(stock));
    assert_eq!(setup::wcs_entity(&world, Some("Setup1")), Some(wcs));
    assert_eq!(op_setup(&world, "Face1"), None);
    let pose = model::transform_of(&world, &wcs).expect("new origin");
    assert_eq!(Some(pose.pos), draft.origin);
    assert_eq!(pose.rot, orientation);
    let replacement_signature = model::geometry_signature(&world, &stock);
    assert_ne!(replacement_signature, stock_signature);
    let after = save_text(&world).expect("after");
    assert!(history.undo(&world));
    assert_eq!(save_text(&world).expect("undo"), before);
    assert_eq!(model::geometry_signature(&world, &stock), stock_signature);
    assert!(history.redo(&world));
    assert_eq!(save_text(&world).expect("redo"), after);
    assert_eq!(
        model::geometry_signature(&world, &stock),
        replacement_signature
    );
}

#[test]
fn guided_finish_revalidates_and_refusal_preserves_redo() {
    let (world, mut history) = legacy_world();
    let draft = guided_changes();
    assert!(history.undo(&world)); // Queue the old WCS edit for redo.
    let before = save_text(&world).expect("before");
    let old_depth = history.done_len();
    {
        let abandoned = draft.clone();
        abandoned.validate(&world).expect("valid preview");
    } // Cancel discards only the draft.
    assert_eq!(save_text(&world).expect("cancel"), before);
    assert_eq!(history.done_len(), old_depth);
    assert!(history.can_redo());

    let invalid = SetupGuideDraft {
        origin: Some(Point3::new(f64::NAN, 0.0, 0.0)),
        ..draft.clone()
    };
    assert!(invalid.finish(&world, &mut history).is_err());
    assert_eq!(
        save_text(&world).expect("invalid origin changed nothing"),
        before
    );

    assert_eq!(draft.validate(&world).expect("still valid"), "Setup1");
    let occupied = model::spawn(&world, "G54");
    assert!(
        matches!(draft.finish(&world, &mut history), Err(CommandError::NameConflict(name)) if name == "G54")
    );
    assert_eq!(model::find_by_name(&world, "G54"), Some(occupied));
    assert!(setup::names(&world).is_empty());
    assert_eq!(history.done_len(), old_depth);
    assert!(history.can_redo());

    model::remove(&world, &occupied);
    assert_eq!(save_text(&world).expect("refusal"), before);
    assert!(history.redo(&world));
    assert!(setup::wcs_entity(&world, None).is_some());
}
