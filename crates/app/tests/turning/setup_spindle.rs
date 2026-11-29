//! #4599 part b1: a setup states the work spindle it runs on. `SetSetupSpindle` writes it as
//! one undo step and refuses a spindle the setup's machine does not state; the program gate
//! refuses an operation whose setup names a spindle its machine lacks; the project file keeps
//! the field (v85) and refuses an empty id as corrupt.
//!
//! Gate map (#4599): covers camcraft_app::commands (setup_spindle), camcraft_app::setup_spindle,
//! camcraft_app::machine (check_ops), camcraft_app::project (setup spindle, v85).

use camcraft_app::commands::{CreateSetup, History, LoadMachine, SetSetupSpindle};
use camcraft_app::machine::Machine;
use camcraft_app::project;
use camcraft_post::machine::WorkSpindle;
use flecs_ecs::prelude::World;

fn lathe(ids: &[&str]) -> Machine {
    Machine {
        model: "TestBench sub lathe".to_owned(),
        kind: Some("lathe".to_owned()),
        work_spindles: ids.iter().map(|id| WorkSpindle { id: (*id).to_owned(), ..WorkSpindle::default() }).collect(),
        ..Default::default()
    }
}

fn doc(ids: &[&str]) -> (World, History) {
    let world = camcraft_app::world::new_world();
    let mut h = History::default();
    h.execute(&world, LoadMachine::new(&world, "sub.mch".into(), Some(lathe(ids))).expect("machine"));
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
    assert_eq!(v["version"], serde_json::json!(85));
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
