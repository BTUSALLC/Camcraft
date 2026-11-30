//! Pins for the analytic prism stock (#4047): its distance is the shell's
//! own exact distance, a turn moves it with the shell, and a shell that
//! is not a prism is refused by name.
//! Provenance: synthetic stock meshes; the brute-force reference is the
//! codebase's exact point-triangle distance (`gouge::dist_pt_tri`).

use super::super::gouge::dist_pt_tri;
use super::*;
use crate::stock::{stock_mesh, StockShape};

fn round(diameter: f64, height: f64) -> Vec<Triangle> {
    stock_mesh(&StockShape::Cylinder { diameter, height }).expect("the cylinder meshes")
}

/// Points on a lattice through, around and far from a 10 x 5 round.
fn probes() -> impl Iterator<Item = Point3> {
    let s = |k: i32| f64::from(k) * 0.73 + 0.011;
    (-10..=10).flat_map(move |i| (-10..=10).flat_map(move |j| (-4..=11).map(move |k| Point3::new(s(i), s(j), s(k)))))
}

#[test]
fn the_prism_distance_is_the_shells_exact_distance() {
    let shell = round(10.0, 5.0);
    let prism = AnalyticPrism::of_shell(&shell).expect("a cylinder is a prism");
    assert_eq!(prism.ring.len(), 32, "the hull is the 32-gon, not the cap centres");
    for p in probes() {
        let truth = shell.iter().map(|t| dist_pt_tri(p, t)).fold(f64::INFINITY, f64::min);
        let got = prism.distance(p);
        assert!((got - truth).abs() <= 1e-9, "at {p:?}: prism {got}, shell {truth}");
    }
}

#[test]
fn a_turned_prism_is_the_turned_shells_prism() {
    // A quarter turn with a mirror: new x = -old z, new y = old x, new z = old y.
    let map = |q: Point3| Point3::new(-q.z, q.x, q.y);
    let shell = round(10.0, 5.0);
    let moved: Vec<Triangle> = shell.iter().map(|t| Triangle::new(map(t.a), map(t.b), map(t.c))).collect();
    let turned = AnalyticPrism::of_shell(&shell).expect("prism").mapped(map);
    assert_eq!(Some(&turned), AnalyticPrism::of_shell(&moved).as_ref());
    for p in probes() {
        let truth = moved.iter().map(|t| dist_pt_tri(p, t)).fold(f64::INFINITY, f64::min);
        assert!((turned.distance(p) - truth).abs() <= 1e-9, "at {p:?}");
    }
}

#[test]
fn a_shell_that_is_no_prism_is_refused_by_name() {
    let (o, x, y, z) = (Point3::ZERO, Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0), Point3::new(0.0, 0.0, 1.0));
    let tet = vec![Triangle::new(o, y, x), Triangle::new(o, x, z), Triangle::new(o, z, y), Triangle::new(x, y, z)];
    assert!(AnalyticPrism::of_shell(&tet).is_none());
    let Err(e) = SdfField::from_prism(&tet, 0.25, 4) else { panic!("a tetrahedron is no prism") };
    assert!(e.to_string().contains("not a straight prism"), "{e}");
}

#[test]
fn the_prism_field_reads_material_inside_and_air_outside() {
    let f = SdfField::from_prism(&round(10.0, 5.0), 0.25, 4).expect("field");
    assert_eq!(f.brick_count(), 0, "a closed form stores no brick");
    // Deep inside: clamped to the band, negative. On the rim: zero-ish.
    assert_eq!(f.distance(Point3::new(0.1, 0.1, 2.5)), -f.cap());
    let near = f.distance(Point3::new(0.1, 0.1, 4.9));
    assert!(near < 0.0 && near > -0.3, "{near}");
    let above = f.distance(Point3::new(0.1, 0.1, 5.2));
    assert!(above > 0.0 && above < 0.3, "{above}");
    assert_eq!(f.distance(Point3::new(9.0, 0.1, 2.5)), f.cap());
}
