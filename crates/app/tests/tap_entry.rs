//! A tap's way in (#5180): a tap cuts only the thread form, between the
//! hole's minor and major diameters, so the hole must be drilled to the
//! tap-drill size before it. A Drill operation that taps a hole the
//! program ahead has not opened - nothing drilled, a drill narrower than
//! the thread's minor diameter, or a Drill moved after it - is refused by
//! name at generate, as #992 refuses a thread mill; the same tap after a
//! tap drill generates, verifies clean and posts.
//!
//! Provenance: public handbook tapping (the tap-drill hole is made first,
//! at least to the minor diameter, deeper than the thread; ISO 68-1 basic
//! minor diameter D1 = D - 1.082532 P); our own fixtures.
//!
//! Gate map (M4.4): covers app::operation (tap_entry, drill_prior, stamp),
//! app::rest (prior_plan, prior_digest), app::commands (GenerateOperation,
//! ReorderOperation), app::posting.
//! Lane shape (M4.4): all tests here run in seconds.

mod common;
mod thread_support;

use flecs_ecs::prelude::World;

use camcraft_app::commands::{CreateOperation, GenerateOperation, History, ReorderOperation};
use camcraft_app::drilling::CycleChoice;
use camcraft_app::model;
use camcraft_app::operation::{self, OpParams, OpStatus, SrcRef};
use camcraft_app::posting;
use camcraft_app::tools::Tool;

use thread_support::*;

const TAP: &str = "TAP-M8";

/// An M8 x 1.25 tap: the catalog's M6 tap at the M8 size.
fn tap_m8() -> Tool {
    Tool { diameter: 8.0, shank_d: 8.0, pitch: 1.25, flute_len: 25.0, ..catalog_tool("TAP-M6") }
}

fn tap_world() -> (World, History) {
    bare_world(R_M8, &[(TAP, tap_m8())])
}

/// The tap: a Drill operation with the tap cycle (`cycle`) into the M8
/// hole at the origin, down to the thread's floor.
fn tap_params(cycle: CycleChoice) -> OpParams {
    let mut p = drill(4.0, FLOOR);
    if let OpParams::Drill { cycle: c, .. } = &mut p {
        *c = cycle;
    }
    p
}

/// Create "Tap1" and generate it: the refusal's words, or empty when it generated.
fn try_tap(world: &World, history: &mut History, cycle: CycleChoice) -> String {
    let op = CreateOperation::new(world, "Tap1", TAP, SrcRef::Entity("disc".into()), tap_params(cycle));
    history.execute(world, op.expect("an undrilled tap is a valid operation to make"));
    generate(world, history)
}

fn generate(world: &World, history: &mut History) -> String {
    match GenerateOperation::new(world, "Tap1") {
        Ok(cmd) => {
            history.execute(world, cmd);
            String::new()
        }
        Err(e) => e.to_string(),
    }
}

fn status(world: &World, name: &str) -> OpStatus {
    operation::status_of(world, &model::find_by_name(world, name).expect("op"))
}

#[test]
fn a_tap_with_nothing_drilled_ahead_is_refused_by_name() {
    for cycle in [CycleChoice::Tap, CycleChoice::FloatingTap, CycleChoice::Auto] {
        let (world, mut history) = tap_world();
        let msg = try_tap(&world, &mut history, cycle);
        assert!(msg.contains("the hole at (0.000, 0.000) is not drilled yet"), "{cycle:?}: {msg}");
        assert!(msg.contains("add a drilling operation of at least the 6.647 mm minor diameter"), "{cycle:?}: {msg}");
        assert_eq!(status(&world, "Tap1"), OpStatus::Never, "{cycle:?}: no path is cached for a refused tap");
        assert!(!posting::verification_gate(&world).is_empty(), "{cycle:?}: nothing posts");
    }
}

#[test]
fn a_tap_drill_ahead_opens_the_hole_and_the_tap_generates() {
    let (world, mut history) = tap_world();
    drill_ahead(&world, &mut history, tap_drill_for(R_M8), DRILL_FLOOR);
    assert_eq!(try_tap(&world, &mut history, CycleChoice::Tap), "", "the drilled tap generates");
    assert_eq!(status(&world, "Tap1"), OpStatus::Ok);
    assert_eq!(posting::verification_gate(&world), Vec::<String>::new(), "the post gate");
}

#[test]
fn a_drill_narrower_than_the_minor_diameter_or_too_shallow_is_refused() {
    let (world, mut history) = tap_world();
    drill_ahead(&world, &mut history, 5.0, DRILL_FLOOR);
    let msg = try_tap(&world, &mut history, CycleChoice::Tap);
    assert!(msg.contains("not drilled yet") && msg.contains("stands at z 20.000"), "{msg}");
    // The tap drill's point ends above the tap's own lowest point.
    let (world, mut history) = tap_world();
    drill_ahead(&world, &mut history, tap_drill_for(R_M8), FLOOR + 1.0);
    let msg = try_tap(&world, &mut history, CycleChoice::Tap);
    assert!(msg.contains("not drilled yet") && msg.contains("above the tap's lowest point"), "{msg}");
}

#[test]
fn moving_the_drill_after_the_tap_marks_it_stale_and_refuses_it() {
    let (world, mut history) = tap_world();
    drill_ahead(&world, &mut history, tap_drill_for(R_M8), DRILL_FLOOR);
    assert_eq!(try_tap(&world, &mut history, CycleChoice::Tap), "");
    assert_eq!(status(&world, "Tap1"), OpStatus::Ok);
    history.execute(&world, ReorderOperation::new(&world, "Drill1", "Tap1", true).expect("reorder"));
    assert_eq!(status(&world, "Tap1"), OpStatus::Stale, "the program ahead of the tap changed");
    assert!(!posting::verification_gate(&world).is_empty(), "a stale tap does not post");
    let msg = generate(&world, &mut history);
    assert!(msg.contains("not drilled yet"), "{msg}");
}

#[test]
fn a_tap_into_a_hole_the_stock_already_has_needs_no_drill_ahead() {
    // Stock made from the model: the M8 hole is in the raw stock at its
    // minor diameter, so the tap has air to enter with nothing cut ahead.
    use camcraft_app::commands::{AddTool, ImportModel, SetStock};
    use camcraft_app::schema::Location;
    use camcraft_app::stock::StockShape;
    let world = camcraft_app::world::new_world();
    let mut history = History::default();
    history.execute(&world, AddTool::new(&world, TAP, tap_m8()).expect("tool"));
    history.execute(&world, ImportModel::from_mesh("disc", disc_with_hole(R_M8)));
    let stock = SetStock::new(&world, StockShape::FromModel { source: "disc".into() }, Location::default());
    history.execute(&world, stock.expect("stock from the model"));
    assert_eq!(try_tap(&world, &mut history, CycleChoice::Tap), "", "the stock's own hole is open to the tap");
    assert_eq!(status(&world, "Tap1"), OpStatus::Ok);
}
