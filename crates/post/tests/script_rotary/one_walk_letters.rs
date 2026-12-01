//! THE one walk, pinned at the record (#5013): the same multi-
//! operation program the sim-side pin walks
//! (`sim::tests::the_one_walk_feeds_every_consumer`), posted through
//! `post::dump` - the record's commanded A/B letters are the walk's
//! resolved letters, move for move, on a machine whose strokes state
//! A -170..170, B -180..180; the return to upright commands the
//! in-stroke branch home, never the [180, 180] swing; the second
//! operation's first lean reads canonical (the fresh walk); and the
//! machine check passes the record because it judges the SAME walk.
//! Two more probes on a narrow-stroke machine: a lean that fits only
//! on its canonical branch commands the canonical pair (never the
//! unchecked A100 the round-2 review saw), and a lean no branch fits
//! is refused by name.
//!
//! Provenance: RS-274 modal rotary words; the branch law is
//! `cl::pose`'s own. Gate map: covers post::dump (the walk), the
//! machine check (`pose_problems` on the resolved letters) and
//! `cl::pose::letters`.

use camcraft_post::cl::{Move, MoveKind, RotaryTravel, Toolpath, angles_to_axis};
use camcraft_post::geometry::Point3;
use camcraft_post::machine::{MachineCheck, parse_mch};
use camcraft_post::post::{self, Dump};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn axis(a: f64, b: f64) -> [f64; 3] {
    angles_to_axis([a, b, 0.0]).expect("the letters state a direction")
}

fn feed(from: [f64; 3], to: [f64; 3], axis: Option<[f64; 3]>) -> Move {
    let m = Move::new(
        MoveKind::Feed,
        p(from[0], from[1], from[2]),
        p(to[0], to[1], to[2]),
        Some(600.0),
    );
    match axis {
        Some(a) => m.with_axis(a),
        None => m,
    }
}

fn rapid(from: [f64; 3], to: [f64; 3], axis: Option<[f64; 3]>) -> Move {
    let m = Move::new(
        MoveKind::Rapid,
        p(from[0], from[1], from[2]),
        p(to[0], to[1], to[2]),
        None,
    );
    match axis {
        Some(a) => m.with_axis(a),
        None => m,
    }
}

/// The sim-side pin's program, byte for byte.
fn program() -> (Toolpath, Toolpath) {
    let up = [0.0, 0.0, 1.0];
    let op1 = Toolpath::new(vec![
        feed([0.0, 0.0, 20.0], [0.0, 0.0, 22.0], Some(axis(80.0, -10.0))),
        rapid([0.0, 0.0, 22.0], [0.0, 0.0, 24.0], Some(up)),
        feed([0.0, 0.0, 24.0], [0.0, 0.0, 26.0], Some(axis(85.0, -175.0))),
        feed([0.0, 0.0, 26.0], [0.0, 0.0, 28.0], Some(axis(60.0, -120.0))),
        feed([0.0, 0.0, 28.0], [0.0, 0.0, 30.0], Some(axis(60.0, -60.0))),
        feed([0.0, 0.0, 30.0], [0.0, 0.0, 32.0], Some(up)),
        feed([0.0, 0.0, 32.0], [0.0, 0.0, 34.0], Some(axis(30.0, -170.0))),
    ]);
    let op2 = Toolpath::new(vec![
        feed([0.0, 0.0, 45.0], [0.0, 0.0, 47.0], Some(axis(30.0, -170.0))),
        feed([0.0, 0.0, 47.0], [0.0, 0.0, 49.0], Some(axis(30.0, -150.0))),
    ]);
    (op1, op2)
}

/// A tilting-head machine JSON with stated strokes per letter, in the
/// parts-tree shape the post's own reader parses.
fn head(a: (f64, f64), b: (f64, f64)) -> serde_json::Value {
    serde_json::json!({
        "general": { "model": "ONE WALK TILTHEAD" },
        "kinematics": { "default": { "parts": [
            { "id": "a", "name": "A", "type": "rotary", "axis": [1.0, 0.0, 0.0], "travel": { "min": a.0, "max": a.1 } },
            { "id": "b", "name": "B", "type": "rotary", "axis": [0.0, 1.0, 0.0], "travel": { "min": b.0, "max": b.1 } }
        ] } }
    })
}

fn dump_of(path: &Toolpath, name: &str, travel: RotaryTravel) -> Vec<post::cnc::Record> {
    let d = Dump {
        op_name: name,
        tool_number: 1,
        tool_name: "BN-0600",
        tool_diameter: 6.0,
        rpm: 8000.0,
        clearance_z: 20.0,
        retract_z: 10.0,
        top_z: 0.0,
        wcs: 1,
        origin: [0.0; 3],
        stock: [-20.0, 20.0, -20.0, 20.0],
        stock_top_z: 0.0,
        rotary_travel: travel,
        ..Default::default()
    };
    post::dump(path, &d)
}

/// The commanded A/B letters of the record's moves.
fn letters_of(records: &[post::cnc::Record]) -> Vec<[f64; 3]> {
    records
        .iter()
        .filter_map(|r| match r {
            post::cnc::Record::Move(m) => m.abc.map(|a| [a[0], a[1], a[2]]),
            _ => None,
        })
        .collect()
}

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

#[test]
fn the_one_walk_posts_the_same_letters() {
    let travel = RotaryTravel {
        a: Some((-170.0, 170.0)),
        b: Some((-180.0, 180.0)),
    };
    let (op1, op2) = program();
    let want = [
        vec![
            [80.0, -10.0, 0.0],
            [0.0; 3],
            [95.0, 5.0, 0.0],
            [120.0, 60.0, 0.0],
            [120.0, 120.0, 0.0],
            [0.0; 3],
            [150.0, 10.0, 0.0],
        ],
        vec![[30.0, -170.0, 0.0], [30.0, -150.0, 0.0]],
    ];
    // The record: two sections, one stream, one walk per section.
    let mut records = dump_of(&op1, "Op1", travel);
    records.extend(dump_of(&op2, "Op2", travel));
    let read = letters_of(&records);
    assert_eq!(read.len(), 9, "one lettered record per move: {read:?}");
    for (k, w) in want.iter().flatten().enumerate() {
        assert!(
            close(read[k], *w),
            "the record's letters {k}: {:?} != {:?}",
            read[k],
            w
        );
    }
    // The machine check reads the SAME walk: clean.
    let m =
        parse_mch(&head((-170.0, 170.0), (-180.0, 180.0)).to_string()).expect("the machine parses");
    let mut check = MachineCheck::default();
    check.check_path(&m, None, &op1, [0.0; 3], [false; 3], true);
    check.check_path(&m, None, &op2, [0.0; 3], [false; 3], true);
    assert!(
        check.problems.is_empty(),
        "the check judged the same walk: {:?}",
        check.problems
    );
}

#[test]
fn a_lean_that_fits_only_canonical_commands_canonical() {
    // The round-2 probe on a narrow machine: an upright rapid, then a
    // lean whose canonical pair (A80, B170) is in stroke and whose
    // flipped branch (A100, B-10) is the nearer turn from home but
    // outside an A stroke of -90..90. The record commands the
    // canonical pair - the unchecked A100 of the round-2 review never
    // posts - and the check passes it.
    let travel = RotaryTravel {
        a: Some((-90.0, 90.0)),
        b: Some((-180.0, 180.0)),
    };
    let t = Toolpath::new(vec![
        rapid([0.0, 0.0, 50.0], [0.0, 0.0, 20.0], Some([0.0, 0.0, 1.0])),
        feed([0.0, 0.0, 20.0], [10.0, 0.0, 20.0], Some(axis(80.0, 170.0))),
    ]);
    let records = dump_of(&t, "F1", travel);
    let read = letters_of(&records);
    assert_eq!(read.len(), 2, "{read:?}");
    assert_eq!(read[0], [0.0; 3], "the #3300 opening zeros");
    assert!(
        close(read[1], [80.0, 170.0, 0.0]),
        "the canonical pair, never the out-of-stroke A100: {:?}",
        read[1]
    );
    let m =
        parse_mch(&head((-90.0, 90.0), (-180.0, 180.0)).to_string()).expect("the machine parses");
    let mut check = MachineCheck::default();
    check.check_path(&m, None, &t, [0.0; 3], [false; 3], true);
    assert!(
        check.problems.is_empty(),
        "the check passes the in-stroke branch: {:?}",
        check.problems
    );
}

#[test]
fn a_lean_no_branch_fits_is_refused_by_name() {
    // Both branches of the lean sit outside the strokes: the walk
    // stands on its nearest branch and the check refuses the move by
    // name - never a silent pass.
    let travel = RotaryTravel {
        a: Some((-90.0, 90.0)),
        b: Some((-90.0, 90.0)),
    };
    let t = Toolpath::new(vec![feed(
        [0.0, 0.0, 20.0],
        [0.0, 0.0, 22.0],
        Some(axis(0.0, 180.0)),
    )]);
    let records = dump_of(&t, "NoFit", travel);
    let read = letters_of(&records);
    assert_eq!(read.len(), 1, "{read:?}");
    assert!(
        close(read[0], [0.0, 180.0, 0.0]),
        "the first stated pose keeps canonical (the walk's pinned guard): {:?}",
        read[0]
    );
    let m = parse_mch(&head((-90.0, 90.0), (-90.0, 90.0)).to_string()).expect("the machine parses");
    let mut check = MachineCheck::default();
    check.check_path(&m, None, &t, [0.0; 3], [false; 3], true);
    assert!(
        check
            .problems
            .iter()
            .any(|s| s.contains("move 0") && s.contains("B") && s.contains("the travel is")),
        "refused by name: {:?}",
        check.problems
    );
}
