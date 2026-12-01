//! #4303: the 2D Contour finish records save and load whole, step the
//! file above the unconditional version, and leave a file without them at its old version.
//! Provenance: our own file format (`project/file.rs`).
//!
//! Gate map: covers app::project (wire, apply, file).

use camcraft_app::commands::{AddTool, CreateOperation, History, SetStock};
use camcraft_app::machining2d::ContourFinish;
use camcraft_app::model;
use camcraft_app::operation::{OpParams, SrcRef, seed_params};
use camcraft_app::project::{self, CONTOUR_FINISH_PROJECT_VERSION, PROJECT_VERSION};
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use camcraft_app::world::new_world;
use flecs_ecs::prelude::World;

fn with_contour(finish: Option<ContourFinish>, feed: Option<f64>) -> World {
    let world = new_world();
    let mut h = History::default();
    let stock = SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 50.0, dz: 10.0 }, Location::default());
    h.execute(&world, stock.expect("stock"));
    let tool = catalog().into_iter().find(|(n, _)| *n == "EM-0600-4FL").map(|(_, t)| t).expect("catalog");
    h.execute(&world, AddTool::new(&world, "EM-0600-4FL", tool).expect("tool"));
    let mut params = seed_params(camcraft_app::operation::OpType::Contour.ordinal());
    if let OpParams::Contour { finish: f, finish_feed, .. } = &mut params {
        *f = finish;
        *finish_feed = feed;
    }
    h.execute(&world, CreateOperation::new(&world, "C1", "EM-0600-4FL", SrcRef::Stock, params).expect("create"));
    world
}

fn version(text: &str) -> u64 {
    serde_json::from_str::<serde_json::Value>(text).expect("json")["version"].as_u64().expect("version")
}

fn contour_of(world: &World) -> OpParams {
    let e = model::find_by_name(world, "C1").expect("op");
    model::operation_of(world, &e).expect("operation").params
}

#[test]
fn finish_records_round_trip_and_step_the_version() {
    let f = ContourFinish { allowance: 0.3, passes: 2, spring_passes: 1 };
    let world = with_contour(Some(f), Some(650.0));
    let text = project::save_text(&world).expect("save");
    assert_eq!(version(&text), u64::from(CONTOUR_FINISH_PROJECT_VERSION), "a finish record steps the file");
    let back = new_world();
    project::open(&back, &text).expect("open");
    let OpParams::Contour { finish, finish_feed, .. } = contour_of(&back) else { panic!("not a contour") };
    assert_eq!(finish, Some(f));
    assert_eq!(finish_feed, Some(650.0));
    assert_eq!(project::save_text(&back).expect("save again"), text, "byte-identical round trip");
    // The feed override alone is kept too, and steps the file.
    let world = with_contour(None, Some(650.0));
    let text = project::save_text(&world).expect("save");
    assert_eq!(version(&text), u64::from(CONTOUR_FINISH_PROJECT_VERSION));
}

#[test]
fn a_contour_without_finish_keeps_its_version_and_keys() {
    let world = with_contour(None, None);
    let text = project::save_text(&world).expect("save");
    assert_eq!(version(&text), u64::from(PROJECT_VERSION), "no record, no step");
    assert!(!text.contains("finish"), "no finish key is written: {text}");
    let back = new_world();
    project::open(&back, &text).expect("open");
    let OpParams::Contour { finish, finish_feed, .. } = contour_of(&back) else { panic!("not a contour") };
    assert_eq!((finish, finish_feed), (None, None), "a missing record keeps the old behavior");
}

#[test]
fn an_older_reader_cannot_read_a_finish_file() {
    // The finish step stands above every version a reader without the
    // records accepts, including the unconditional project version.
    const { assert!(CONTOUR_FINISH_PROJECT_VERSION > PROJECT_VERSION) };
    const { assert!(project::NEWEST_PROJECT_VERSION >= CONTOUR_FINISH_PROJECT_VERSION) };
    // A reader refuses a version above its newest, so it never drops the
    // records silently: the same file one step past this build's newest.
    let world = with_contour(Some(ContourFinish::DEFAULT), None);
    let text = project::save_text(&world).expect("save");
    let mut doc: serde_json::Value = serde_json::from_str(&text).expect("json");
    let future = project::NEWEST_PROJECT_VERSION + 1;
    doc["version"] = future.into();
    match project::open(&new_world(), &doc.to_string()) {
        Err(project::ProjectError::UnsupportedVersion(v)) if v == future => {}
        other => panic!("expected UnsupportedVersion({future}), got {other:?}"),
    }
}

#[test]
fn a_downgraded_finish_file_keeps_its_records_and_restores_the_version_barrier() {
    let expected = ContourFinish { allowance: 0.3, passes: 2, spring_passes: 1 };
    let world = with_contour(Some(expected), Some(650.0));
    let text = project::save_text(&world).expect("save");
    assert!(version(&text) > u64::from(PROJECT_VERSION));
    let mut doc: serde_json::Value = serde_json::from_str(&text).expect("json");
    doc["version"] = PROJECT_VERSION.into();
    let back = new_world();
    project::open(&back, &doc.to_string()).expect("current reader keeps known finish records");
    let OpParams::Contour { finish, finish_feed, .. } = contour_of(&back) else { panic!("not a contour") };
    assert_eq!(finish, Some(expected));
    assert_eq!(finish_feed, Some(650.0));
    let saved = project::save_text(&back).expect("save restored records");
    assert!(version(&saved) > u64::from(PROJECT_VERSION), "finish records must restore the barrier");
}
