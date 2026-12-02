//! #4720 / #5098: the feed-start height of a plunge - its default (no key),
//! the MCP set through `edit_operation` (the undoable `EditOperationParams`),
//! undo, the door refusal of a negative offset, the save / reopen round trip,
//! and the by-name refusal on operation kinds that do not read `feed_start`.
//! Provenance: our own operation parameter and its MCP patch contract.
//!
//! Gate map: covers app::mcp (edit_operation, add_operation),
//! app::project::approach (FeedStartDto), app::commands::operation
//! (EditOperationParams, CreateOperation), app::operation::types::sane,
//! app::operation::types::links.

use crate::{Client, tmp_dir};
use camcraft_app::links::FeedStart;
use camcraft_app::operation::{KindInfo, OpType, seed_params};
use serde_json::{Value, json};

fn pocket_client() -> Client {
    let mut c = Client::new();
    c.ok("set_stock", json!({ "box": { "dx": 60.0, "dy": 60.0, "dz": 20.0 } }));
    c.ok("add_tool", json!({ "catalog": "EM-0600-4FL" }));
    c.ok("add_operation", json!({ "kind": "2D Pocket", "tool": "EM-0600-4FL", "name": "P1" }));
    c
}

fn feed_start(c: &mut Client) -> Value {
    let job = c.ok("get_job", json!({}));
    job["operations"][0]["params"]["pocket"]["links"]["approach"]["feed_start"].clone()
}

fn set(v: Value) -> Value {
    json!({ "name": "P1", "params": { "links": { "approach": { "feed_start": v } } } })
}

#[test]
fn feed_start_default_is_auto_and_writes_no_key() {
    assert_eq!(camcraft_app::links::Approach::DEFAULT.feed_start, camcraft_app::links::FeedStart::Auto);
    let mut c = pocket_client();
    assert_eq!(feed_start(&mut c), Value::Null, "the default writes no key");
}

#[test]
fn mcp_sets_feed_start_undoes_and_refuses_a_negative_offset() {
    let mut c = pocket_client();
    c.ok("edit_operation", set(json!({ "mode": "above_material", "value": 0.0 })));
    assert_eq!(feed_start(&mut c), json!({ "mode": "above_material", "value": 0.0 }));
    c.ok("edit_operation", set(json!({ "mode": "absolute_z", "value": 1.5 })));
    assert_eq!(feed_start(&mut c), json!({ "mode": "absolute_z", "value": 1.5 }));
    let before = c.ok("get_job", json!({}));
    let msg = c.refused("edit_operation", set(json!({ "mode": "above_material", "value": -1.0 })));
    assert!(msg.contains("feed-start"), "{msg}");
    assert_eq!(c.ok("get_job", json!({})), before, "a refused patch changes nothing");
    c.ok("undo", json!({}));
    assert_eq!(feed_start(&mut c), json!({ "mode": "above_material", "value": 0.0 }), "undo restores the previous value");
    c.ok("undo", json!({}));
    assert_eq!(feed_start(&mut c), Value::Null, "undo restores Auto");
}

#[test]
fn feed_start_round_trips_through_save_and_reopen() {
    let dir = tmp_dir("feed-start");
    let mut c = pocket_client();
    c.ok("edit_operation", set(json!({ "mode": "absolute_z", "value": 0.5 })));
    let path = dir.join("job.camproj");
    c.ok("save_project", json!({ "path": path.display().to_string() }));
    let text = std::fs::read_to_string(&path).expect("saved");
    assert!(text.contains("\"feed_start\""), "{text}");
    let mut d = Client::new();
    d.ok("open_project", json!({ "path": path.display().to_string() }));
    assert_eq!(feed_start(&mut d), json!({ "mode": "absolute_z", "value": 0.5 }), "the value loads back");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mcp_refuses_stated_feed_start_on_3d_pocket_and_other_kinds_that_do_not_read_it() {
    for kind in ["3D Pocket", "2D Adaptive", "2D Offset", "Circular", "Slot", "Bore"] {
        let mut c = Client::new();
        c.ok("set_stock", json!({ "box": { "dx": 60.0, "dy": 50.0, "dz": 20.0 } }));
        c.ok("add_tool", json!({ "catalog": "EM-0600-4FL" }));
        // Adding with default Auto succeeds.
        c.ok("add_operation", json!({ "kind": kind, "tool": "EM-0600-4FL", "name": "P1" }));
        let before = c.ok("get_job", json!({}));
        for patch in [
            json!({ "mode": "above_material", "value": 0.0 }),
            json!({ "mode": "absolute_z", "value": 1.5 }),
        ] {
            let msg = c.refused("edit_operation", set(patch.clone()));
            assert!(msg.contains(kind), "{kind} ({patch}): {msg}");
            assert!(msg.contains("feed-start"), "{kind} ({patch}): {msg}");
            assert_eq!(c.ok("get_job", json!({})), before, "{kind} ({patch}): refused edit changes nothing");
        }
        let add_msg = c.refused(
            "add_operation",
            json!({
                "kind": kind, "tool": "EM-0600-4FL", "name": "P2",
                "params": { "links": { "approach": { "feed_start": { "mode": "absolute_z", "value": 1.5 } } } }
            }),
        );
        assert!(add_msg.contains(kind), "{kind} add: {add_msg}");
        assert!(add_msg.contains("feed-start"), "{kind} add: {add_msg}");
        assert_eq!(c.ok("get_job", json!({})), before, "{kind}: refused add creates nothing");
    }
}

#[test]
fn mcp_accepts_stated_feed_start_on_2d_contour() {
    let mut c = Client::new();
    c.ok("set_stock", json!({ "box": { "dx": 60.0, "dy": 60.0, "dz": 20.0 } }));
    c.ok("add_tool", json!({ "catalog": "EM-0600-4FL" }));
    c.ok(
        "add_operation",
        json!({
            "kind": "2D Contour", "tool": "EM-0600-4FL", "name": "C1",
            "params": { "links": { "approach": { "feed_start": { "mode": "above_material", "value": 0.5 } } } }
        }),
    );
    let job = c.ok("get_job", json!({}));
    assert_eq!(
        job["operations"][0]["params"]["contour"]["links"]["approach"]["feed_start"],
        json!({ "mode": "above_material", "value": 0.5 })
    );
    c.ok(
        "edit_operation",
        json!({ "name": "C1", "params": { "links": { "approach": { "feed_start": { "mode": "absolute_z", "value": 2.0 } } } } }),
    );
    let job = c.ok("get_job", json!({}));
    assert_eq!(
        job["operations"][0]["params"]["contour"]["links"]["approach"]["feed_start"],
        json!({ "mode": "absolute_z", "value": 2.0 })
    );
}

#[test]
fn every_kind_with_links_outside_contour_and_pocket_refuses_stated_feed_start_by_name() {
    let mut non_readers = 0usize;
    for info in KindInfo::ALL {
        let mut params = seed_params(info.ty.ordinal());
        let Some(links) = params.links_mut() else {
            continue;
        };
        assert_eq!(links.approach.feed_start, FeedStart::Auto, "{} seed starts on Auto", info.label);
        assert_eq!(params.named_refusal(), None, "{} default Auto passes", info.label);
        assert!(params.is_sane(), "{} default Auto is sane", info.label);
        for fs in [FeedStart::AboveMaterial(0.0), FeedStart::AbsoluteZ(1.0)] {
            params.links_mut().expect("has links").approach.feed_start = fs;
            if matches!(info.ty, OpType::Contour | OpType::Pocket) {
                assert_eq!(params.named_refusal(), None, "{} accepts {fs:?}", info.label);
                assert!(params.is_sane(), "{} is sane with {fs:?}", info.label);
            } else {
                non_readers += 1;
                let msg = params.named_refusal().unwrap_or_else(|| panic!("{} must refuse {fs:?}", info.label));
                assert!(msg.contains(info.label), "{} ({fs:?}): {msg}", info.label);
                assert!(msg.contains("feed-start"), "{} ({fs:?}): {msg}", info.label);
                assert!(!params.is_sane(), "{} is not sane with {fs:?}", info.label);
            }
        }
    }
    assert!(non_readers >= 16, "expected at least 8 non-reading kinds * 2 cases, got {non_readers}");
}
