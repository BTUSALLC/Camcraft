//! The whole-output band guard (#3490): a crossed tip, an over-wide
//! station and a clean band read through the one door. Synthetic paths
//! use an exact analytic radius read, with the same real-radius law.

use super::*;
use crate::cl::{Move, PathBuilder};
use crate::geometry::Point3;

fn radial(_x: f64, y: f64, z: f64) -> f64 {
    (y * y + z * z).sqrt()
}

fn path(moves: Vec<(Point3, Point3, MoveKind)>) -> Toolpath {
    let mut b = PathBuilder::new(moves[0].0);
    for (_from, to, kind) in moves {
        b.push(kind, to, None);
    }
    b.finish()
}

#[test]
fn a_crossed_axis_tip_is_read_at_its_real_radius_and_refused() {
    // A ball center 0.5 mm off the axis with a 3 mm ball puts the tip
    // 2.5 mm out on the other side. A clamp at 0 would call it covered.
    let crossed = |_x: f64, y: f64, z: f64| radial(0.0, y, z) - 3.0;
    let real = |x: f64, y: f64, z: f64| crossed(x, y, z).abs();
    let base = path(vec![
        (Point3::ZERO, Point3::new(0.0, 0.5, 0.0), MoveKind::Rapid),
        (Point3::new(0.0, 0.5, 0.0), Point3::new(4.0, 0.5, 0.0), MoveKind::Feed),
    ]);
    let e = guard_band(&base, (0.0, 1.0), &real, "Rotary Parallel")
        .expect_err("a tip 2.500 mm out of a 0..1 band");
    let msg = e.to_string();
    assert!(msg.contains("cut move 1") && msg.contains("2.500"), "{msg}");
    assert!(msg.contains("0.000..1.000"), "{msg}");
}

#[test]
fn a_clean_cut_in_the_band_passes_the_whole_output_guard() {
    let base = path(vec![
        (Point3::ZERO, Point3::new(0.0, 3.0, 0.0), MoveKind::Rapid),
        (Point3::new(0.0, 3.0, 0.0), Point3::new(4.0, 3.0, 0.0), MoveKind::Feed),
        (Point3::new(4.0, 3.0, 0.0), Point3::new(4.0, 6.0, 0.0), MoveKind::Rapid),
    ]);
    assert!(guard_band(&base, (2.0, 4.0), &radial, "Rotary Contour").is_ok());
}

#[test]
fn a_plunge_outside_the_band_is_named_by_the_guard() {
    let base = Toolpath::new(vec![Move::new(
        MoveKind::Plunge,
        Point3::new(0.0, 0.0, 12.0), // relink air, never read
        Point3::new(0.0, 9.0, 0.0),
        None,
    )]);
    let e = guard_band(&base, (2.0, 4.0), &radial, "Rotary Contour")
        .expect_err("a plunge landing at radius 9");
    assert!(e.to_string().contains("9.000"), "{e}");
}
