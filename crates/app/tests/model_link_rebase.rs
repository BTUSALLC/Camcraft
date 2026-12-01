//! #3691: a save into another folder keeps each relative model link on the
//! same file. The link is written again relative to the new folder as one
//! undo step, the saved file has the new text, and the link still reads the
//! file from there; absolute links and a save into the same folder change
//! nothing; a failed save leaves the links and the history as they were.
//! The script and MCP save door obeys the same law.
//! Provenance: our own fixtures over our own commands.
//!
//! Gate map (#3691): covers app::commands::model_link_rebase, app::project
//! (save), app::script::api (v_save), app::mcp::tools (save_project).

use std::path::{Path, PathBuf};

use flecs_ecs::prelude::World;
use serde_json::{json, Value};

use camcraft_app::commands::model_link_rebase::{link_from, save_rebased};
use camcraft_app::commands::{History, ImportModel, RebaseModelLinks};
use camcraft_app::mcp::Server;
use camcraft_app::schema::ModelSource;
use camcraft_app::world::new_world;
use camcraft_app::{model, model_source, project};

fn testdata(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/models").join(name)
}

/// A temporary root with `old/parts/part.stl` (a copy of `cube.stl`) and an
/// empty `new/` folder.
struct Root(PathBuf);

impl Root {
    fn new(tag: &str) -> Self {
        let root = std::env::temp_dir().join(format!("camcraft-3691-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("old/parts")).expect("old/parts");
        std::fs::create_dir_all(root.join("new")).expect("new");
        std::fs::copy(testdata("cube.stl"), root.join("old/parts/part.stl")).expect("copy cube");
        Root(root)
    }
    fn at(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn source_of(world: &World, name: &str) -> Option<ModelSource> {
    model::find_by_name(world, name).and_then(|e| model_source::of(world, &e))
}

/// The model `part` imported, its link made relative to `old/`.
fn linked_relative(root: &Root) -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, ImportModel::new(&root.at("old/parts/part.stl")).expect("import"));
    let e = model::find_by_name(&world, "part").expect("part");
    let src = model_source::of(&world, &e).expect("linked");
    model_source::set(&world, &e, Some(&ModelSource { path: "parts/part.stl".into(), ..src }));
    h.mark_clean();
    (world, h)
}

#[test]
fn the_link_text_from_a_folder_is_relative_with_slashes() {
    let base = std::env::temp_dir().join("camcraft-3691-paths");
    assert_eq!(link_from(&base.join("a"), &base.join("a/parts/x.stl")), "parts/x.stl");
    assert_eq!(link_from(&base.join("new"), &base.join("old/parts/x.stl")), "../old/parts/x.stl");
    assert_eq!(link_from(&base.join("a/b/c"), &base.join("a/x.stl")), "../../x.stl");
    assert_eq!(link_from(&base.join("a"), &base.join("a/./b/../x.stl")), "x.stl", "dots are read, not kept");
}

#[test]
fn a_save_into_another_folder_rewrites_the_relative_link_as_one_undo_step() {
    let root = Root::new("save");
    let (world, mut h) = linked_relative(&root);
    let sha = source_of(&world, "part").expect("linked").sha256;
    let (from, to) = (root.at("old/job.camproj"), root.at("new/job.camproj"));
    let (saved, count) = save_rebased(&world, &mut h, Some(&from), &to, |w| project::save(w, &to));
    saved.expect("saved");
    assert_eq!(count, 1);
    let now = source_of(&world, "part").expect("still linked");
    assert_eq!(now.path, "../old/parts/part.stl");
    assert_eq!(now.sha256, sha, "the digest does not change");
    assert!(to.parent().expect("folder").join(&now.path).is_file(), "the link reads the same file from the new folder");
    // The saved file has the new text.
    let reopened = new_world();
    project::load(&reopened, &to).expect("load");
    assert_eq!(source_of(&reopened, "part").map(|s| s.path).as_deref(), Some("../old/parts/part.stl"));
    // One undo step puts the old text back.
    assert!(h.undo(&world));
    assert_eq!(source_of(&world, "part").map(|s| s.path).as_deref(), Some("parts/part.stl"));
}

#[test]
fn absolute_links_the_same_folder_and_a_new_project_change_nothing() {
    let root = Root::new("same");
    let (world, _) = linked_relative(&root);
    assert!(RebaseModelLinks::new(&world, Some(&root.at("old/a.camproj")), &root.at("old/b.camproj")).is_none(), "same folder");
    assert!(RebaseModelLinks::new(&world, None, &root.at("new/a.camproj")).is_none(), "a project not saved before");
    let e = model::find_by_name(&world, "part").expect("part");
    let abs = root.at("old/parts/part.stl").to_string_lossy().into_owned();
    let src = model_source::of(&world, &e).expect("linked");
    model_source::set(&world, &e, Some(&ModelSource { path: abs, ..src }));
    assert!(RebaseModelLinks::new(&world, Some(&root.at("old/a.camproj")), &root.at("new/a.camproj")).is_none(), "an absolute link");
}

#[test]
fn a_failed_save_leaves_the_link_and_the_history_as_they_were() {
    let root = Root::new("fail");
    let (world, mut h) = linked_relative(&root);
    let (from, to) = (root.at("old/job.camproj"), root.at("missing/job.camproj"));
    let (saved, count) = save_rebased(&world, &mut h, Some(&from), &to, |w| project::save(w, &to));
    assert!(saved.is_err(), "a save into a missing folder fails");
    assert_eq!(count, 1, "the rewrite was tried");
    assert_eq!(source_of(&world, "part").map(|s| s.path).as_deref(), Some("parts/part.stl"), "the link is back");
    assert!(!h.is_dirty(), "the history is back at the saved point");
}

fn call(server: &mut Server, id: i64, name: &str, args: Value) -> Value {
    let reply = server
        .handle(&json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": args } }))
        .expect("a request gets a response");
    let result = &reply["result"];
    assert!(result["isError"] != json!(true), "{name} refused: {reply}");
    result["structuredContent"].clone()
}

fn mcp_link(server: &mut Server, id: i64) -> Option<String> {
    let job = call(server, id, "get_job", json!({}));
    job["models"].as_array()?.iter().find(|m| m["name"] == json!("part"))?["source"]["path"].as_str().map(str::to_owned)
}

#[test]
fn the_mcp_save_into_another_folder_rewrites_the_relative_link_too() {
    let root = Root::new("mcp");
    let (world, _) = linked_relative(&root);
    let from = root.at("old/job.camproj");
    project::save(&world, &from).expect("save the relative project");
    let mut server = Server::new();
    call(&mut server, 1, "open_project", json!({ "path": from }));
    assert_eq!(mcp_link(&mut server, 2).as_deref(), Some("parts/part.stl"));
    let to = root.at("new/job.camproj");
    call(&mut server, 3, "save_project", json!({ "path": to }));
    assert_eq!(mcp_link(&mut server, 4).as_deref(), Some("../old/parts/part.stl"));
    call(&mut server, 5, "undo", json!({}));
    assert_eq!(mcp_link(&mut server, 6).as_deref(), Some("parts/part.stl"), "one undo step");
}
