//! #4599 part b1: a setup states the work spindle it runs on. `SetSetupSpindle` writes it as
//! one undo step and refuses a spindle the setup's machine does not state; the program gate
//! refuses an operation whose setup names a spindle its machine lacks; the project file keeps
//! the field (the conditional v94 step: only a file that states a spindle says 94) and refuses
//! an empty id as corrupt.
//!
//! Gate map (#4599): covers camcraft_app::commands (setup_spindle), camcraft_app::setup_spindle,
//! camcraft_app::machine (check_ops), camcraft_app::project (setup spindle, v94).

use camcraft_app::commands::{CreateSetup, History, LoadMachine, SetSetupSpindle};
use camcraft_app::machine::Machine;
use camcraft_app::project;
use camcraft_post::machine::WorkSpindle;
use flecs_ecs::prelude::World;

fn lathe(ids: &[&str]) -> Machine {
    lathe_of("lathe", ids)
}

fn lathe_of(kind: &str, ids: &[&str]) -> Machine {
    Machine {
        model: "TestBench sub lathe".to_owned(),
        kind: Some(kind.to_owned()),
        work_spindles: ids.iter().map(|id| WorkSpindle { id: (*id).to_owned(), ..WorkSpindle::default() }).collect(),
        ..Default::default()
    }
}

fn doc(ids: &[&str]) -> (World, History) {
    doc_on(lathe(ids))
}

fn doc_on(machine: Machine) -> (World, History) {
    let world = camcraft_app::world::new_world();
    let mut h = History::default();
    h.execute(&world, LoadMachine::new(&world, "sub.mch".into(), Some(machine)).expect("machine"));
    h.execute(&world, CreateSetup::new(&world, Some("Main"), None).expect("setup 1"));
    h.execute(&world, CreateSetup::new(&world, Some("Sub"), None).expect("setup 2"));
    (world, h)
}

fn spindle(world: &World, setup: &str) -> Option<String> {
    camcraft_app::setup::def_of(world, setup).and_then(|d| d.spindle)
}

#[test]
fn a_setup_states_its_work_spindle_as_one_undo_step() {
    let (world, mut h) = doc(&["main", "sub"]);
    assert_eq!(spindle(&world, "Sub"), None);
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    assert_eq!(spindle(&world, "Sub").as_deref(), Some("sub"));
    h.undo(&world);
    assert_eq!(spindle(&world, "Sub"), None);
    h.redo(&world);
    assert_eq!(spindle(&world, "Sub").as_deref(), Some("sub"));
    let again = SetSetupSpindle::new(&world, "Sub", Some("sub".into()));
    assert!(again.is_err(), "a no-op is refused");
}

#[test]
fn a_spindle_the_machine_does_not_state_is_refused_by_name() {
    let (world, _h) = doc(&["main"]);
    let err = SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect_err("refused").to_string();
    assert!(err.contains("sub") && err.contains("TestBench sub lathe") && err.contains("main"), "{err}");
    let err = SetSetupSpindle::new(&world, "Sub", Some(String::new())).expect_err("empty").to_string();
    assert!(err.contains("work spindle"), "{err}");
    assert!(SetSetupSpindle::new(&world, "Nope", Some("main".into())).is_err(), "unknown setup");
}

#[test]
fn the_gate_refuses_a_setup_on_a_spindle_its_machine_lacks() {
    let (world, mut h) = doc(&["main", "sub"]);
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let ok = camcraft_app::setup_spindle::problems(&world, "Sub", &lathe(&["main", "sub"]));
    assert!(ok.is_empty(), "{ok:?}");
    let bad = camcraft_app::setup_spindle::problems(&world, "Sub", &lathe(&["main"]));
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("Sub") && bad[0].contains("'sub'") && bad[0].contains("TestBench sub lathe"), "{bad:?}");
}

#[test]
fn the_project_file_keeps_the_spindle_and_refuses_an_empty_id() {
    let (world, mut h) = doc(&["main", "sub"]);
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let text = project::save_text(&world).expect("save");
    assert!(text.contains("\"spindle\": \"sub\""), "the setup row writes the spindle");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(v["version"], serde_json::json!(94), "a stated spindle is the conditional v94 step");
    let dir = std::env::temp_dir().join(format!("camcraft-4599-b1-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("sub.camproj");
    std::fs::write(&path, &text).expect("write");
    let back = camcraft_app::world::new_world();
    project::load(&back, &path).expect("load");
    assert_eq!(spindle(&back, "Sub").as_deref(), Some("sub"));
    assert_eq!(spindle(&back, "Main"), None);
    let corrupt = text.replace("\"spindle\": \"sub\"", "\"spindle\": \"\"");
    std::fs::write(&path, corrupt).expect("write");
    let err = project::load(&camcraft_app::world::new_world(), &path).expect_err("corrupt").to_string();
    assert!(err.contains("spindle"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_that_states_no_spindle_keeps_the_ordinary_version() {
    // Two work spindles on the machine, but no setup states one and no Transfer: no v94 step.
    let (world, mut h) = doc(&["main", "sub"]);
    let text = project::save_text(&world).expect("save");
    assert!(!text.contains("\"spindle\""), "no setup writes the key");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(v["version"], serde_json::json!(project::PROJECT_VERSION), "the unconditional version");
    // Stating one steps the file to v94; clearing it steps it back.
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let v: serde_json::Value = serde_json::from_str(&project::save_text(&world).expect("save")).expect("json");
    assert_eq!(v["version"], serde_json::json!(94));
    h.undo(&world);
    let v: serde_json::Value = serde_json::from_str(&project::save_text(&world).expect("save")).expect("json");
    assert_eq!(v["version"], serde_json::json!(project::PROJECT_VERSION), "back to the unconditional version");
}

#[test]
fn a_spindle_file_reads_here_and_a_newer_version_stays_refused() {
    let (world, mut h) = doc(&["main", "sub"]);
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let text = project::save_text(&world).expect("save");
    let back = camcraft_app::world::new_world();
    project::open(&back, &text).expect("this build reads v94");
    assert_eq!(spindle(&back, "Sub").as_deref(), Some("sub"));
    // A reader without the step (v93 is the newest before it) refuses a v94 file by its
    // version; this build refuses anything past its own newest step the same way.
    let mut newer: serde_json::Value = serde_json::from_str(&text).expect("json");
    newer["version"] = serde_json::json!(project::NEWEST_PROJECT_VERSION + 1);
    let err = project::open(&camcraft_app::world::new_world(), &newer.to_string()).expect_err("newer refused");
    assert!(
        matches!(err, project::ProjectError::UnsupportedVersion(v) if v == project::NEWEST_PROJECT_VERSION + 1),
        "{err}"
    );
    assert_eq!(project::NEWEST_PROJECT_VERSION, 94, "v94 is the newest step this build reads");
}

/// A 2D Pocket with an explicit retract feed (#4719's conditional step).
fn pocket_with_retract_feed() -> camcraft_app::operation::OpParams {
    use camcraft_app::links::{Approach, Link, Links};
    use camcraft_app::operation::{Height, OpParams};
    OpParams::Pocket {
        stepover: 3.0,
        stock_to_leave: 0.0,
        clearance_z: Height::fixed(10.0),
        retract_z: Some(Height::fixed(5.0)),
        top_z: Height::fixed(0.0),
        bottom_z: Height::fixed(-5.0),
        stepdown: 2.5,
        feed: 800.0,
        plunge_feed: 200.0,
        climb: true,
        strategy: camcraft_app::machining2d::PocketStrategy::Zigzag,
        optimal_load: 0.2,
        entry: camcraft_app::machining3d::Entry3D::Plunge,
        helix_radius: 1.5,
        blend_turns: false,
        blend_radius: None,
        links: Links {
            level: Link::Clearance,
            pass: Link::Retract,
            approach: Approach { plunge_height: 1.0, retract_feed: Some(2540.0), ..Approach::DEFAULT },
            ..Links::PLANAR
        },
        tilt: None,
        rest: Default::default(),
        corner_relief: Default::default(),
        pass_start: Default::default(),
        picks: Default::default(),
    }
}

#[test]
fn a_spindle_file_that_also_holds_a_retract_feed_says_the_sub_spindle_step() {
    // A save writes the highest step a file holds. The sub-spindle step must stand above
    // the retract-feed step, or a reader whose newest step is the retract feed would open
    // the file and drop the setup's spindle.
    use camcraft_app::commands::{AddTool, CreateOperation, ImportModel};
    use camcraft_app::geometry::{Point3, cube};
    use camcraft_app::operation::SrcRef;
    let (world, mut h) = doc_on(lathe_of("mill-turn", &["main", "sub"]));
    let (tool_name, tool) = camcraft_app::tools::catalog()
        .into_iter()
        .find(|(n, _)| *n == "EM-0600-4FL")
        .expect("catalog tool");
    h.execute(&world, AddTool::new(&world, tool_name, tool).expect("tool"));
    h.execute(&world, ImportModel::from_mesh("boss", cube(Point3::new(15.0, 10.0, -10.0), Point3::new(25.0, 20.0, 0.0))));
    h.execute(
        &world,
        CreateOperation::new(&world, "P1", "EM-0600-4FL", SrcRef::Entity("boss".into()), pocket_with_retract_feed())
            .expect("pocket"),
    );
    let fed: serde_json::Value = serde_json::from_str(&project::save_text(&world).expect("save")).expect("json");
    assert_eq!(fed["version"], serde_json::json!(project::RETRACT_FEED_PROJECT_VERSION), "the retract feed alone");
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let text = project::save_text(&world).expect("save");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(
        v["version"],
        serde_json::json!(project::SUB_SPINDLE_PROJECT_VERSION),
        "a stated spindle steps the file above the retract feed"
    );
    // A reader whose newest step is the retract feed must refuse a spindle file.
    const { assert!(project::SUB_SPINDLE_PROJECT_VERSION > project::RETRACT_FEED_PROJECT_VERSION) };
    let back = camcraft_app::world::new_world();
    project::open(&back, &text).expect("this build reads both");
    assert_eq!(spindle(&back, "Sub").as_deref(), Some("sub"));
}
