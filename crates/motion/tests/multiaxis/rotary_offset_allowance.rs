//! #4620: Rotary Offset keeps the radial stock allowance at the model skin.
//! Gate map: covers camcraft_motion::multiaxis::rotary_offset (the wrap
//! ladder's radial level law) with the crate's own revolved-bar fixtures.
//! Provenance: original closed cylinder meshes and tip-radius measurements;
//! no vendor material consulted.

use camcraft_motion::cl::MoveKind;
use camcraft_motion::geometry::{Point3, Triangle};
use camcraft_motion::links::Links;
use camcraft_motion::load::DEFAULT_OPTIMAL_LOAD;
use camcraft_motion::machining2d::PocketStrategy;
use camcraft_motion::machining3d::{Entry3D, Pocket3DParams};
use camcraft_motion::multiaxis::{AxisControl, rotary_offset_in};

const TAU: f64 = std::f64::consts::TAU;
const SKIN: f64 = 10.0;
const STOCK: f64 = 11.0;
const LEAVE: f64 = 0.3;
const TOL: f64 = 0.05;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}

/// A closed cylinder about Z: a meridian swept at `n` sectors, with the
/// diagonal split the rotary fixtures use so no wall patch folds.
fn cylinder(radius: f64, n: usize) -> Vec<Triangle> {
    let v = |j: usize, z: f64| {
        let th = TAU * j as f64 / n as f64;
        p3(radius * th.cos(), radius * th.sin(), z)
    };
    let mut t = Vec::new();
    for j in 0..n {
        let (a, b, c, d) = (v(j, 0.0), v(j + 1, 0.0), v(j, 20.0), v(j + 1, 20.0));
        t.push(Triangle::new(a, b, d));
        t.push(Triangle::new(a, d, c));
        t.push(Triangle::new(p3(0.0, 0.0, 0.0), b, a));
        t.push(Triangle::new(p3(0.0, 0.0, 20.0), c, d));
    }
    t
}

fn params() -> Pocket3DParams {
    Pocket3DParams {
        pass_start: Default::default(),
        links: Links::ROUGH3D,
        tool_diameter: 6.0,
        stepover: 2.0,
        stock_to_leave: LEAVE,
        clearance_z: 20.0,
        top_z: 20.0,
        bottom_z: 0.0,
        stepdown: 1.0,
        feed: 600.0,
        plunge_feed: 150.0,
        climb: true,
        strategy: PocketStrategy::Zigzag,
        retract_z: None,
        entry: Entry3D::Plunge,
        helix_radius: 1.0,
        optimal_load: DEFAULT_OPTIMAL_LOAD,
    }
}

/// The tip radius of a cut move, straight from the posted position (the
/// M13 pivot law posts the tip; the ball center is one radius further out).
fn tip_radius(q: Point3) -> f64 {
    (q.x * q.x + q.y * q.y).sqrt()
}

#[test]
fn a_skin_level_keeps_the_radial_stock_allowance() {
    let part = cylinder(SKIN, 36);
    let stock = cylinder(STOCK, 36);
    let path = rotary_offset_in(
        &part,
        Some(&stock),
        &params(),
        &AxisControl { lead_deg: 0.0, lag_deg: 0.0, max_tilt_deg: None },
    )
    .expect("the fatter stock and the part's skin make a wrap ladder");

    // The skin level is the slice of cut radii around the part's own skin.
    // A seam curtain can cut further in at its own station, and deeper
    // levels sit a whole stepdown below, so neither belongs to this band.
    let skin_cuts: Vec<f64> = path
        .moves
        .iter()
        .filter(|m| m.kind != MoveKind::Rapid && m.to.z >= 2.0 && m.to.z <= 18.0)
        .map(|m| tip_radius(m.to))
        .filter(|r| *r >= SKIN - 0.1 && *r <= SKIN + 0.75)
        .collect();
    assert!(skin_cuts.len() > 100, "the skin has too few cuts: {}", skin_cuts.len());
    let wanted = SKIN + LEAVE;
    let deepest = skin_cuts.iter().fold(f64::INFINITY, |a, b| a.min(*b));
    let highest = skin_cuts.iter().fold(0.0f64, |a, b| a.max(*b));
    assert!(
        (deepest - wanted).abs() <= TOL,
        "a skin cut dips to {deepest}, expected {wanted} +- {TOL}"
    );
    assert!(
        (highest - wanted).abs() <= TOL,
        "the highest skin cut stands off at {highest}, expected {wanted} +- {TOL}"
    );
}
