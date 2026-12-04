//! #4480: a failed generation is a record on its operation. It reads
//! `Failed` with its reason while the inputs keep the stamp that the failed
//! run read; it goes through undo and redo, save and load; a successful
//! generation removes it; the post refuses the old cache; a file without
//! the record loads as before.
//! Provenance: our own tests (design note of #4480).
//!
//! Gate map: covers app::commands (RecordGenerationFailure,
//! GenerateOperation, DeleteOperation), app::operation (failure, stamp),
//! app::posting, app::project (wire, apply, failure_dto).

use camcraft_app::commands::{
    AddTool, CommandError, CreateOperation, DeleteOperation, EditOperationParams, GenerateOperation, History,
    RecordGenerationFailure, SetStock,
};
use camcraft_app::geometry::Point3;
use camcraft_app::model;
use camcraft_app::operation::{self, Height, OpParams, OpStatus, SrcRef};
use camcraft_app::posting;
use camcraft_app::project;
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use camcraft_app::world::new_world;
use flecs_ecs::prelude::World;

const WHY: &str = "Face1: the test refuses it";

fn face(stepover: f64) -> OpParams {
    OpParams::Face {
        holes: Default::default(),
        blend_turns: false,
        blend_radius: None,
        tilt: None,
        stepover,
        clearance_z: Height::fixed(25.0),
        cut_z: Height::fixed(19.5),
        top_z: None,
        stepdown: None,
        feed: 1200.0,
        plunge_feed: 300.0,
        climb: true,
        picks: Default::default(),
    }
}

/// Stock, a tool and a generated face op, then a refused generation of it.
fn failed_world() -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    let stock = SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Location::default());
    h.execute(&world, stock.expect("stock"));
    let tool = catalog().into_iter().find(|(n, _)| *n == "EM-0400-2FL").map(|(_, t)| t).expect("catalog");
    h.execute(&world, AddTool::new(&world, "EM-0400-2FL", tool).expect("tool"));
    let op = CreateOperation::new(&world, "Face1", "EM-0400-2FL", SrcRef::Stock, face(3.0));
    h.execute(&world, op.expect("op"));
    h.execute(&world, GenerateOperation::new(&world, "Face1").expect("generate"));
    assert_eq!(status(&world), OpStatus::Ok);
    let err = CommandError::MachiningAt { msg: WHY.into(), at: Point3::new(1.0, 2.0, 3.0) };
    h.execute(&world, RecordGenerationFailure::new(&world, "Face1", &err).expect("record"));
    (world, h)
}

fn status(world: &World) -> OpStatus {
    let e = model::find_by_name(world, "Face1").expect("op");
    operation::status_of(world, &e)
}

fn failure(world: &World) -> Option<operation::GenFailure> {
    let e = model::find_by_name(world, "Face1").expect("op");
    operation::failure_of(world, &e)
}

fn moves(world: &World) -> usize {
    let e = model::find_by_name(world, "Face1").expect("op");
    model::toolpath_of(world, &e).map_or(0, |t| t.path.moves.len())
}

#[test]
fn a_failed_generation_reads_failed_with_its_reason_and_keeps_the_old_cache() {
    let (world, _h) = failed_world();
    assert_eq!(status(&world), OpStatus::Failed);
    let f = failure(&world).expect("the record");
    assert_eq!(f.message, WHY, "the reason without the generic prefix");
    assert_eq!(f.at, Some([1.0, 2.0, 3.0]));
    assert!(moves(&world) > 0, "the old cache stays for reference");
}

#[test]
fn the_post_refuses_a_failed_operation_by_its_reason() {
    let (world, _h) = failed_world();
    posting::post_set(&world, &camcraft_app::schema::PostRef::Named("Haas".into()));
    let message = posting::post_setup_unwritten(&world).expect_err("the old cache of a failed op never posts");
    assert!(message.contains("Face1: its last generation failed") && message.contains(WHY), "{message}");
}

#[test]
fn an_input_edit_ends_the_record_and_its_undo_brings_it_back() {
    let (world, mut h) = failed_world();
    h.execute(&world, EditOperationParams::new(&world, "Face1", face(2.5)).expect("edit"));
    assert_eq!(status(&world), OpStatus::Stale, "the record is about other inputs");
    assert!(h.undo(&world));
    assert_eq!(status(&world), OpStatus::Failed, "the same inputs again: the record applies");
}

#[test]
fn undo_and_redo_of_the_record_are_one_step() {
    let (world, mut h) = failed_world();
    assert!(h.undo(&world));
    assert_eq!((status(&world), failure(&world)), (OpStatus::Ok, None));
    assert!(h.redo(&world));
    assert_eq!(status(&world), OpStatus::Failed);
    assert_eq!(failure(&world).map(|f| f.message), Some(WHY.to_owned()));
}

#[test]
fn the_same_failure_again_is_no_new_undo_step() {
    let (world, _h) = failed_world();
    let err = CommandError::MachiningAt { msg: WHY.into(), at: Point3::new(1.0, 2.0, 3.0) };
    assert!(RecordGenerationFailure::new(&world, "Face1", &err).is_err());
}

#[test]
fn a_successful_generation_removes_the_record_and_its_undo_restores_it() {
    let (world, mut h) = failed_world();
    h.execute(&world, GenerateOperation::new(&world, "Face1").expect("generate"));
    assert_eq!((status(&world), failure(&world)), (OpStatus::Ok, None));
    assert!(h.undo(&world));
    assert_eq!(status(&world), OpStatus::Failed);
}

#[test]
fn undo_of_a_delete_brings_the_record_back() {
    let (world, mut h) = failed_world();
    h.execute(&world, DeleteOperation::new(&world, "Face1").expect("delete"));
    assert!(h.undo(&world));
    assert_eq!(status(&world), OpStatus::Failed);
}

#[test]
fn save_and_load_keep_the_record_byte_for_byte() {
    let (world, _h) = failed_world();
    let text = project::save_text(&world).expect("save");
    assert!(text.contains("\"failure\""), "the record is in the file");
    let loaded = new_world();
    project::open(&loaded, &text).expect("load");
    assert_eq!(status(&loaded), OpStatus::Failed);
    assert_eq!(failure(&loaded), failure(&world));
    assert_eq!(project::save_text(&loaded).expect("resave"), text, "byte-identical round trip");
}

#[test]
fn a_file_without_the_record_loads_as_before_and_writes_no_key() {
    let (world, mut h) = failed_world();
    assert!(h.undo(&world), "back to the file of before #4480: no record");
    let text = project::save_text(&world).expect("save");
    assert!(!text.contains("\"failure\""), "no record, no key");
    let loaded = new_world();
    project::open(&loaded, &text).expect("an older file loads");
    assert_eq!((status(&loaded), failure(&loaded)), (OpStatus::Ok, None));
}

#[test]
fn a_failure_spot_that_is_not_finite_is_refused_on_load() {
    let bad = project::FailureDto { stamp: None, message: WHY.into(), at: Some([f64::NAN, 0.0, 0.0]) };
    assert!(bad.to_failure("Face1").is_err());
    let good = project::FailureDto { at: Some([1.0, 2.0, 3.0]), ..bad };
    assert_eq!(good.to_failure("Face1").map(|f| f.at).ok(), Some(Some([1.0, 2.0, 3.0])));
}
