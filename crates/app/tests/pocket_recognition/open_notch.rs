//! #5181: an open U notch a little wider than the tool. The notch is
//! 3.5 mm wide with an R1.75 round end, reaches 2.7 mm into a 30 x 20 x
//! 10 block from its +Y edge, and has its floor at Z 3.5. A 3 mm end
//! mill fits with 0.25 mm on each side, so 2D Pocket and 3D Pocket on
//! the recognised floor cut it: the tool enters past the open edge and
//! the floor is cleared up to the round end, with no gouge. A notch
//! narrower than the tool is still refused by name.
//!
//! Provenance: our own fixture (`pocket_support::open_notch_block`); no
//! vendor material consulted.

use super::*;
use camcraft_app::operation::{self, retype_params};
use camcraft_app::schema::{Location, Operation};

const TOOL: &str = "EM-0300-2FL";
const FLOOR: f64 = 3.5;

/// The notch block in a stock box of its own size, the 3 mm tool, and
/// the one recognised feature.
fn notch_world(w: f64) -> (World, Pocket) {
    let (world, mut h) = world_with(pocket_support::open_notch_block(w, 2.7, FLOOR, 10.0, 16));
    let loc = Location { pos: Point3::new(0.0, 0.0, 0.0), ..Default::default() };
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 30.0, dy: 20.0, dz: 10.0 }, loc).expect("stock"));
    let t = catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t).expect("catalog");
    h.execute(&world, AddTool::new(&world, TOOL, t).expect("tool"));
    let p = only(&world);
    (world, p)
}

/// The op `detect_pockets {create}` makes for `p`, as `kind`.
fn notch_op(world: &World, p: &Pocket, kind: OpType) -> Operation {
    let plan = recognize::plan_operation(world, p, TOOL, None).expect("a plan");
    let params = if kind == OpType::Pocket { plan.params } else { retype_params(&plan.params, kind as usize) };
    Operation {
        tool: TOOL.into(),
        src: plan.src,
        params,
        stamp: None,
        setup: None,
        area: Default::default(),
        coolant: Default::default(),
        after: Default::default(),
        suppressed: false,
    }
}

fn cut(world: &World, o: &Operation) -> Result<(Vec<camcraft_app::cl::Move>, Vec<Warning>), String> {
    operation::generate(world, o, "").map(|(t, w)| (t.moves, w)).map_err(|e| e.to_string())
}

#[test]
fn the_notch_reads_as_one_open_pocket_with_one_open_span() {
    let (_w, p) = notch_world(3.5);
    assert_eq!(p.kind, PocketKind::Open, "{p:?}");
    assert_eq!(p.open_spans.len(), 1, "{p:?}");
    assert_eq!(p.islands, 0);
    let r = p.min_corner_radius.expect("the round end");
    assert!((r - 1.75).abs() < 0.05, "{r}");
    assert!((p.floor_z - FLOOR).abs() < EPS, "{p:?}");
}

#[test]
fn an_open_notch_wider_than_the_tool_is_cut_by_2d_and_3d_pocket() {
    let (world, p) = notch_world(3.5);
    for kind in [OpType::Pocket, OpType::Pocket3D] {
        let o = notch_op(&world, &p, kind);
        let (moves, warnings) = cut(&world, &o).unwrap_or_else(|e| panic!("{kind:?}: the 3 mm tool fits the 3.5 mm notch: {e}"));
        let bad: Vec<_> = warnings
            .iter()
            .filter(|w| matches!(w, Warning::Gouge { .. } | Warning::ShankHit { part: true, .. } | Warning::SweepHit { part: true, .. } | Warning::RapidInPart { .. }))
            .collect();
        assert!(bad.is_empty(), "{kind:?}: {bad:?}");
        let feeds: Vec<_> = moves.iter().filter(|m| m.kind != MoveKind::Rapid).collect();
        let floor: Vec<_> = feeds.iter().filter(|m| (m.to.z - FLOOR).abs() < 1e-6).collect();
        assert!(!floor.is_empty(), "{kind:?}: a pass on the floor");
        // The centre keeps 0.25 mm off each side wall ...
        assert!(feeds.iter().all(|m| m.to.x.abs() <= 0.25 + 1e-3), "{kind:?}: off the side walls");
        // ... and off the round end (centre Y 9.05, radius 1.75 - 1.5).
        let end = |m: &&&camcraft_app::cl::Move| m.to.x.hypot(m.to.y - 9.05);
        assert!(floor.iter().all(|m| m.to.y >= 9.05 || end(m) <= 0.25 + 1e-3), "{kind:?}: off the round end");
        // The floor is cleared from the round end out to the open edge.
        let lo = floor.iter().map(|m| m.to.y).fold(f64::INFINITY, f64::min);
        let hi = floor.iter().map(|m| m.to.y).fold(f64::NEG_INFINITY, f64::max);
        // The centre's deepest point is Y 8.8 (9.05 - 0.25), a little
        // short of it on the arc's chords.
        assert!(lo <= 8.85, "{kind:?}: reaches the round end: {lo}");
        // 3D stops `OPEN_SLACK` (0.01 mm) inside an open edge (#1749).
        assert!(hi >= 10.0 - 0.011, "{kind:?}: reaches the open edge: {hi}");
    }
}

#[test]
fn an_open_notch_narrower_than_the_tool_is_still_refused_by_name() {
    let (world, p) = notch_world(2.8);
    let e = cut(&world, &notch_op(&world, &p, OpType::Pocket)).expect_err("2D: the 3 mm tool does not fit");
    assert!(e.contains("narrower than the tool"), "{e}");
    let e = cut(&world, &notch_op(&world, &p, OpType::Pocket3D)).expect_err("3D: the 3 mm tool does not fit");
    assert!(e.contains("too narrow for the 3 mm tool"), "{e}");
}
