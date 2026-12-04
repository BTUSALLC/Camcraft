//! Provenance: our own #5461 fixture; an exact carried stock face bounds axial clearance.
//! Gate map: covers app::operation (contour_stock, carried_stock), app::setup_relative.

use camcraft_app::cl::Toolpath;
use camcraft_app::commands::{AlignPartToSetup, MoveModel, SetStock};
use camcraft_app::geometry::{Point3, quat_from_yaw};
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;

use super::contour_dive_carried::{
    assert_centre_cut_refusal, carried_dive_in, refusal, small_block,
};

fn distant_face(angle: f64, y: f64) -> Result<(Toolpath, Vec<String>), String> {
    let first = (
        StockShape::Box {
            dx: 297.8,
            dy: 20.0,
            dz: 108.0,
        },
        Location {
            pos: Point3::new(0.0, y, 0.0),
            ..Default::default()
        },
    );
    carried_dive_in(
        first,
        small_block(),
        |_, _| {},
        |world, h| {
            let placement = Location {
                pos: Point3::new(0.0, -y, 0.0),
                rot: quat_from_yaw(angle),
            };
            h.execute(
                world,
                AlignPartToSetup::new(world, "Setup2", Some(placement))
                    .expect("near-lattice setup"),
            );
            // Inverse placement keeps the boss and dive at their original
            // coordinates in Setup2, beside the snapped incoming face.
            let boss = Location {
                pos: Point3::new(y * angle.sin(), y * angle.cos(), 0.0),
                rot: quat_from_yaw(-angle),
            };
            h.execute(
                world,
                MoveModel::new(world, "boss", boss).expect("boss in Setup2"),
            );
            let (stock, location) = small_block();
            h.execute(
                world,
                SetStock::new(world, stock, location).expect("small declared stock"),
            );
        },
    )
}

/// The exact incoming face is X149.800, but the snapped face is X148.900.
#[test]
fn near_lattice_carry_must_keep_the_exact_incoming_face_for_dive_proof() {
    let err = refusal(
        distant_face(-9e-10, 1e9),
        "the dive must remain inside the exact incoming stock cover",
    );
    assert_centre_cut_refusal(&err);
}

#[test]
fn opposite_near_lattice_rotation_also_refuses_the_incoming_face() {
    let err = refusal(
        distant_face(9e-10, -1e9),
        "the opposite near-lattice rotation must not shrink the incoming face",
    );
    assert_centre_cut_refusal(&err);
}

#[test]
fn exact_translation_keeps_a_dive_clear_of_the_incoming_face() {
    let (path, warnings) = distant_face(0.0, 1e9).unwrap_or_else(|e| {
        panic!("the exact translated face ends at X148.900; air dive refused: {e}")
    });
    assert!(!path.moves.is_empty());
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn exact_half_turn_keeps_a_dive_clear_of_the_incoming_block() {
    let outcome = carried_dive_in(
        small_block(),
        small_block(),
        |_, _| {},
        |world, h| {
            let half_turn = Location {
                rot: [0.0, 0.0, 1.0, 0.0],
                ..Default::default()
            };
            h.execute(
                world,
                AlignPartToSetup::new(world, "Setup2", Some(half_turn)).expect("exact half turn"),
            );
            h.execute(
                world,
                MoveModel::new(world, "boss", half_turn).expect("boss in Setup2"),
            );
            let (stock, location) = small_block();
            h.execute(
                world,
                SetStock::new(world, stock, location).expect("small declared stock"),
            );
        },
    );
    let (path, warnings) =
        outcome.unwrap_or_else(|e| panic!("the exact half turn must keep the air dive: {e}"));
    assert!(!path.moves.is_empty());
    assert!(warnings.is_empty(), "{warnings:?}");
}
