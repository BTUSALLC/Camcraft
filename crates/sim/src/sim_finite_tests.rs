//! #5675: the replay timeline stays finite. Finite moves far outside
//! any machine envelope can add up to an infinite total; the build
//! keeps the finite prefix and says `truncated`, and `Script::at`
//! never recurses on a non-finite time or total.
//! Provenance: our own tests over our own replay timeline (IEEE 754
//! overflow to infinity).

use super::*;
use crate::cl::{Cycle, CycleKind, Toolpath};
use crate::geo2d::Point2;
use crate::geometry::Point3;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}

/// A path that stands at one point: one rapid of no length.
fn stand(at: Point3) -> Toolpath {
    let mut t = Toolpath::default();
    t.moves.push(Move::new(MoveKind::Rapid, at, at, None));
    t
}

fn slow() -> Traverse {
    Traverse { xy: 1.0, z: 1.0, ..Default::default() }
}

fn assert_finite(sc: &Script) {
    assert!(sc.total.is_finite(), "total {}", sc.total);
    assert!(sc.cum.iter().all(|c| c.is_finite()), "cum {:?}", sc.cum);
    assert_eq!(sc.cum.len(), sc.segs.len());
    assert_eq!(sc.cum.last().copied().unwrap_or(0.0), sc.total);
}

/// The issue's case: A, B gives 1.2e308 s; the connector back to A
/// would make it infinite. The build keeps A and B, drops the third
/// program, and says so.
#[test]
fn connectors_that_sum_past_finite_time_stop_the_build() {
    let (a, b) = (stand(p(0.0, 0.0, 1e306)), stand(p(2e306, 0.0, 0.0)));
    let two = script([("A", &a), ("B", &b)], &slow());
    assert!(two.total.is_finite() && !two.truncated, "{}", two.total);

    let sc = script([("A", &a), ("B", &b), ("A2", &a)], &slow());
    assert_finite(&sc);
    assert!(sc.truncated, "the stop is said");
    assert_eq!(sc.ops, ["A", "B"], "the program with no window is not listed");
    assert_eq!(sc.total, two.total);
    // The playhead answers at every time, and the end stands at B.
    for t in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, sc.total, sc.total * 0.5, 0.0] {
        let _ = sc.at(t);
    }
    let end = sc.at(f64::INFINITY);
    assert!(end.done && end.pos == p(2e306, 0.0, 0.0));
}

/// The same law inside one program: the move that would overflow and
/// every move after it are left out.
#[test]
fn moves_that_sum_past_finite_time_stop_the_build() {
    let mut t = Toolpath::default();
    let (o, far) = (p(0.0, 0.0, 0.0), p(2e306, 0.0, 0.0));
    t.moves.push(Move::new(MoveKind::Rapid, o, far, None));
    t.moves.push(Move::new(MoveKind::Rapid, far, o, None));
    t.moves.push(Move::new(MoveKind::Rapid, o, p(1.0, 0.0, 0.0), None));
    let sc = script([("M", &t)], &slow());
    assert_finite(&sc);
    assert!(sc.truncated);
    assert_eq!(sc.segs.len(), 1);
    assert!(sc.at(f64::NAN).done);
}

/// Dwells join the sum by the same law: a dwell that would overflow
/// stops the build and leaves every kept window finite.
#[test]
fn dwells_that_sum_past_finite_time_stop_the_build() {
    let mut t = Toolpath::default();
    t.moves.push(Move::new(MoveKind::Plunge, p(0.0, 0.0, 0.0), p(0.0, 0.0, -5.0), Some(100.0)));
    t.moves.push(Move::new(MoveKind::Plunge, p(0.0, 0.0, -5.0), p(0.0, 0.0, -5.0), Some(100.0)));
    for first_move in [0, 1] {
        t.cycles.push(Cycle {
            kind: CycleKind::Drill,
            xy: Point2::new(0.0, 0.0),
            r_z: 10.0,
            bottom_z: -5.0,
            entry_z: 0.0,
            peck: 0.0,
            dwell: 1e308,
            first_move,
        });
    }
    let sc = script([("D", &t)], &Traverse::default());
    assert_finite(&sc);
    assert!(sc.truncated);
    assert!(sc.segs.iter().all(|s| (s.secs + s.dwell).is_finite()));
}

/// A hand-made script whose total is not finite: `at` answers at every
/// time and never calls itself.
#[test]
fn at_never_recurses_on_a_non_finite_total() {
    let s = Seg {
        from: p(0.0, 0.0, 0.0),
        to: p(1.0, 0.0, 0.0),
        arc: None,
        secs: 1.0,
        dwell: 0.0,
        feed: None,
        op: 0,
        abc: ([0.0; 3], [0.0; 3]),
        pl: 1.0,
        rl: 0.0,
        rot: None,
        work: None,
    };
    for total in [f64::INFINITY, f64::NAN] {
        let sc = Script { ops: vec!["X".into()], segs: vec![s.clone()], cum: vec![total], total, truncated: false };
        for t in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 0.5, 2.0] {
            let _ = sc.at(t);
        }
    }
}
