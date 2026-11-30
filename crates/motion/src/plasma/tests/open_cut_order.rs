//! Regression pins for open-cut ordering (#4766).

use super::*;

#[test]
fn open_run_inside_a_plate_precedes_the_outline_it_crosses() {
    let loops = vec![rect(0.0, 0.0, 100.0, 100.0)];
    let part = Region::new(loops.clone()).unwrap();
    let run = vec![Point2::new(50.0, 50.0), Point2::new(50.0, 150.0)];
    let path = plasma_profile(&loops, &[run], &part, &params()).unwrap();
    let torches = &path.plasma.as_ref().unwrap().torches;
    let open = torches.iter().position(|t| t.role == ContourRole::Open).unwrap();
    let outline = torches.iter().position(|t| t.role == ContourRole::Outer).unwrap();
    assert!(open < outline, "open run must precede the intersected outline: {torches:?}");
    assert_eq!(torches[open].parent, None, "{torches:?}");
}

#[test]
fn open_run_precedes_each_disjoint_outline_it_crosses() {
    let loops = vec![rect(40.0, 0.0, 60.0, 15.0), rect(0.0, 0.0, 20.0, 20.0)];
    let part = Region::new(loops.clone()).unwrap();
    let run = vec![Point2::new(-10.0, 10.0), Point2::new(70.0, 10.0)];
    let path = plasma_profile(&loops, &[run], &part, &params()).unwrap();
    let torches = &path.plasma.as_ref().unwrap().torches;
    let open = torches.iter().position(|t| t.role == ContourRole::Open).unwrap();
    assert_eq!(torches.iter().filter(|t| t.role == ContourRole::Open).count(), 1, "{torches:?}");
    let outlines: Vec<_> = torches.iter().enumerate()
        .filter(|(_, t)| t.role == ContourRole::Outer)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(outlines.len(), 2, "{torches:?}");
    assert!(outlines.iter().all(|&outline| open < outline), "open run must precede both intersected outlines: {torches:?}");
}

#[test]
fn open_run_that_touches_an_outline_at_its_endpoint_precedes_it() {
    let loops = vec![rect(0.0, 0.0, 100.0, 100.0)];
    let part = Region::new(loops.clone()).unwrap();
    let run = vec![Point2::new(100.0, 50.0), Point2::new(150.0, 50.0)];
    let path = plasma_profile(&loops, &[run], &part, &params()).unwrap();
    let torches = &path.plasma.as_ref().unwrap().torches;
    let open = torches.iter().position(|t| t.role == ContourRole::Open).unwrap();
    let outline = torches.iter().position(|t| t.role == ContourRole::Outer).unwrap();
    assert!(open < outline, "boundary-touching open run must precede the outline: {torches:?}");
}
