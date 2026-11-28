//! Review pins for saved spindle mode and cached generation (#3406).
//! Gate map (M4.4): covers app::project, app::operation::stamp.
use super::*;

fn saved_mode(tag: &str, axial_drill: bool) -> serde_json::Value {
    let (world, mut h) = mill_bar();
    h.execute(
        &world,
        SetPartInSpindle::new(&world, "Setup1", Some(holding())).expect("mode on"),
    );
    h.execute(
        &world,
        SetTableStation::put(&world, "Setup1", station(DRILL, 2)).expect("station"),
    );
    if axial_drill {
        h.execute(
            &world,
            create(&world, "D1", DRILL, drill(vec![])).expect("axial drill"),
        );
    }
    let path = std::env::temp_dir().join(format!(
        "camcraft-4489-{tag}-{}.camproj",
        std::process::id()
    ));
    project::save(&world, &path).expect("save");
    let text = std::fs::read_to_string(&path).expect("read");
    std::fs::remove_file(&path).expect("remove fixture");
    serde_json::from_str(&text).expect("saved JSON")
}

#[test]
fn an_axial_drill_only_file_has_a_version_barrier_for_older_readers() {
    let file = saved_mode("version", true);
    let version = file["version"].as_u64().expect("version");
    assert!(
        version > 84,
        "a v84 reader drops the mode and posts this Drill as milling"
    );
    project::open(&new_world(), &file.to_string()).expect("current reader keeps the mode");
}

#[test]
fn a_plain_mill_file_keeps_the_existing_version() {
    let (world, _h) = mill_bar();
    let path = std::env::temp_dir().join(format!(
        "camcraft-4489-plain-{}.camproj",
        std::process::id()
    ));
    project::save(&world, &path).expect("save plain mill");
    let text = std::fs::read_to_string(&path).expect("read plain mill");
    std::fs::remove_file(&path).expect("remove fixture");
    let file: serde_json::Value = serde_json::from_str(&text).expect("saved JSON");
    assert_eq!(
        file["version"].as_u64(),
        Some(84),
        "ordinary files retain their version"
    );
    project::open(&new_world(), &text).expect("ordinary file still loads");
}

#[test]
fn enabling_the_mode_makes_a_cached_mill_drill_stale() {
    let (world, mut h) = mill_bar();
    h.execute(
        &world,
        create(&world, "D1", DRILL, drill_at(3.0, vec![])).expect("mill drill"),
    );
    h.execute(
        &world,
        GenerateOperation::new(&world, "D1").expect("generate mill drill"),
    );
    let op = model::find_by_name(&world, "D1").expect("drill");
    assert_eq!(
        camcraft_app::operation::status_of(&world, &op),
        OpStatus::Ok
    );
    h.execute(
        &world,
        SetPartInSpindle::new(&world, "Setup1", Some(holding())).expect("mode on"),
    );
    assert_eq!(
        camcraft_app::operation::status_of(&world, &op),
        OpStatus::Stale
    );
    let why = GenerateOperation::new(&world, "D1")
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(
        why.contains("D1") && why.contains("spindle"),
        "off-axis drill is refused by name: {why}"
    );
}

#[test]
fn loading_refuses_a_station_that_does_not_name_a_tool() {
    let mut file = saved_mode("tool", false);
    let setup = file["entities"]
        .as_array_mut()
        .expect("entities")
        .iter_mut()
        .find(|e| e["name"] == "Setup1")
        .expect("setup");
    setup["setup"]["part_in_spindle"]["stations"][0]["tool"] = "NoSuchTool".into();
    let why = project::open(&new_world(), &file.to_string())
        .expect_err("missing tool must be refused")
        .to_string();
    assert!(
        why.contains("Setup1") && why.contains("NoSuchTool"),
        "{why}"
    );
}

#[test]
fn loading_refuses_spindle_mode_on_a_lathe_including_setup_overrides() {
    let original = saved_mode("machine", false);
    for own_machine in [false, true] {
        let mut file = original.clone();
        if own_machine {
            let mut own = file["machine"].clone();
            own["machine"]["kind"] = "lathe".into();
            let setup = file["entities"]
                .as_array_mut()
                .expect("entities")
                .iter_mut()
                .find(|e| e["name"] == "Setup1")
                .expect("setup");
            setup["setup"]["machine"] = own;
        } else {
            file["machine"]["machine"]["kind"] = "lathe".into();
        }
        let why = project::open(&new_world(), &file.to_string())
            .expect_err("lathe mode must be refused")
            .to_string();
        assert!(
            why.contains("Setup1") && why.contains("mill") && why.contains("lathe"),
            "{why}"
        );
    }
}
