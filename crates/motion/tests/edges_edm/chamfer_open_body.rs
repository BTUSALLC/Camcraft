//! The tool-body door of open chamfer runs (#4735): a run that ends at a
//! wall, or that stops within the tool's reach of one, refuses by name.
//!
//! Gate map (#4735): covers camcraft_motion::machining2d (chamfer_open,
//! chamfer_body).
//!
//! The fixture is a step: material over X0..40, Y0..30 up to Z10, and
//! over X20..40 up to Z20. The front edge of the shelf (Y0, Z10) runs
//! from the open side at X0 into the wall at X20.

use camcraft_motion::geo2d::{Loop, Point2, Region};
use camcraft_motion::geometry::{cube, Point3};
use camcraft_motion::machining2d::{
    chamfer_open_runs, chamfer_open_runs_with_body, ChamferBody, ChamferParams, GenError,
};

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Region {
    Region::new(vec![Loop::new(vec![
        Point2::new(x0, y0),
        Point2::new(x1, y0),
        Point2::new(x1, y1),
        Point2::new(x0, y1),
    ])
    .unwrap()])
    .unwrap()
}

fn step(z: f64) -> Result<Option<Region>, GenError> {
    Ok(if z <= 10.0 {
        Some(rect(0.0, 0.0, 40.0, 30.0))
    } else if z <= 20.0 {
        Some(rect(20.0, 0.0, 40.0, 30.0))
    } else {
        None
    })
}

fn params(minimum_cone_radius: f64) -> ChamferParams {
    ChamferParams {
        width: 1.0,
        angle_deg: 45.0,
        minimum_cone_radius,
        clearance_z: 30.0,
        retract_z: None,
        top_z: 10.0,
        feed: 500.0,
        plunge_feed: 100.0,
        climb: true,
        inside: false,
    }
}

/// A 6 mm chamfer mill over the step: its 3 mm body, read in the wall's band.
fn body() -> ChamferBody {
    ChamferBody { radius: 3.0, heights: vec![10.01, 15.0, 19.99] }
}

fn shelf_edge(to_x: f64) -> Vec<Vec<Point2>> {
    vec![vec![Point2::new(0.0, 0.0), Point2::new(to_x, 0.0)]]
}

fn err<T>(r: Result<T, GenError>) -> String {
    match r {
        Ok(_) => panic!("the body door was meant to refuse"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn an_open_chamfer_run_into_a_wall_refuses_by_name() {
    let why = err(chamfer_open_runs_with_body(&shelf_edge(20.0), &params(0.0), &step, &body()));
    assert!(why.contains("the chamfer tool on the selected open edge cuts the model"), "{why}");
    assert!(why.contains("ends at a wall"), "{why}");
    assert!(why.contains("3.000 mm radius"), "{why}");
    assert!(why.contains("pick an edge that ends in air, or a smaller tool"), "{why}");
    // The face-alone door knows no tool: it is the old behaviour.
    assert!(chamfer_open_runs(&shelf_edge(20.0), &params(0.0), &step).is_ok());
}

#[test]
fn an_open_chamfer_run_within_the_body_reach_of_a_wall_refuses() {
    // The run stops 2 mm before the wall. The 1 mm chamfer band is clear
    // of it; the 3 mm body above the cone is not.
    let why = err(chamfer_open_runs_with_body(&shelf_edge(18.0), &params(0.0), &step, &body()));
    assert!(why.contains("ends at a wall"), "{why}");
    assert!(why.contains("at Z 15.000"), "the full radius convicts, above the cone: {why}");
    // The cone alone, just above the top plane, is 1.01 mm wide: clear.
    let low = ChamferBody { radius: 3.0, heights: vec![10.01] };
    assert!(chamfer_open_runs_with_body(&shelf_edge(18.0), &params(0.0), &step, &low).is_ok());
}

#[test]
fn an_open_chamfer_run_clear_of_the_wall_keeps_its_path() {
    // 3.1 mm before the wall: the body passes, and changes no move.
    let checked = chamfer_open_runs_with_body(&shelf_edge(16.9), &params(0.0), &step, &body()).expect("clear");
    let plain = chamfer_open_runs(&shelf_edge(16.9), &params(0.0), &step).expect("plain");
    assert_eq!(checked.moves, plain.moves);
    assert!(!checked.moves.is_empty());
}

#[test]
fn an_open_chamfer_run_with_a_tip_offset_into_a_wall_refuses() {
    let why = err(chamfer_open_runs_with_body(&shelf_edge(20.0), &params(0.5), &step, &body()));
    assert!(why.contains("ends at a wall"), "{why}");
    assert!(chamfer_open_runs(&shelf_edge(20.0), &params(0.5), &step).is_ok());
}

#[test]
fn a_body_with_no_radius_refuses_by_name() {
    let none = ChamferBody { radius: 0.0, heights: vec![15.0] };
    let why = err(chamfer_open_runs_with_body(&shelf_edge(16.9), &params(0.0), &step, &none));
    assert!(why.contains("the chamfer tool's radius must be positive"), "{why}");
    let nan = ChamferBody { radius: f64::NAN, heights: vec![15.0] };
    assert!(chamfer_open_runs_with_body(&shelf_edge(16.9), &params(0.0), &step, &nan).is_err());
}

#[test]
fn the_body_reads_each_band_of_the_model_above_the_top_plane() {
    let facets = cube(Point3::new(0.0, 0.0, 0.0), Point3::new(40.0, 30.0, 20.0)).facets;
    let over = ChamferBody::over(&facets, 10.0, 3.0);
    assert_eq!(over.radius, 3.0);
    assert_eq!(over.heights.len(), 3, "{:?}", over.heights);
    for (got, want) in over.heights.iter().zip([10.01, 15.0, 19.99]) {
        assert!((got - want).abs() < 1e-9, "{:?}", over.heights);
    }
    // Nothing of the model stands above its own top: nothing is read.
    assert!(ChamferBody::over(&facets, 20.0, 3.0).heights.is_empty());
    assert!(ChamferBody::over(&[], 10.0, 3.0).heights.is_empty());
}
