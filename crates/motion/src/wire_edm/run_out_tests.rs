//! #4848: the open run's run-out is judged exactly against the stock. A
//! rib of stock on the run-out line - thinner than the kerf, or thinner
//! than one sample step - is refused by name; a rib beside the line and
//! the plain cut-off still pass. The wire and gap are SYNTHETIC (#290).

use super::*;

/// 100 x 50 plate, and optionally a rib along X at `y0..y1` over `x0..x1`.
fn stock(rib: Option<(f64, f64, f64, f64)>) -> Region {
    let rect = |x0: f64, y0: f64, x1: f64, y1: f64| {
        Loop::new(vec![Point2::new(x0, y0), Point2::new(x1, y0), Point2::new(x1, y1), Point2::new(x0, y1)]).unwrap()
    };
    let mut loops = vec![rect(0.0, 0.0, 100.0, 50.0)];
    loops.extend(rib.map(|(x0, y0, x1, y1)| rect(x0, y0, x1, y1)));
    Region::new(loops).unwrap()
}

fn params(side: WireSide, stock: Region, clearance: f64) -> WireParams {
    WireParams {
        wire_diameter: 0.25,
        gap: 0.04,
        condition: "C110".into(),
        side,
        start: None,
        plane_z: -12.0,
        stock: Some(stock),
        clearance,
        sharp_corners: false,
        tabs: None,
        overlap: 0.0,
    }
}

/// The cut-off across the plate at X60, travelling +Y.
fn cut_off() -> Vec<Vec<Point2>> {
    vec![vec![Point2::new(60.0, 0.0), Point2::new(60.0, 50.0)]]
}

/// A rib 0.2 mm wide (under twice the 0.165 mm kerf offset, so no point
/// of it stands deeper than the offset) 0.6 mm past the plate's edge: the
/// run-out leaves the plate, crosses the rib and would cut it.
#[test]
fn a_run_out_through_a_rib_thinner_than_the_kerf_is_refused_by_name() {
    let rib = stock(Some((0.0, 50.6, 100.0, 50.8)));
    for side in [WireSide::Right, WireSide::Left, WireSide::Centre] {
        let why = wire_contour(&[], &cut_off(), &params(side, rib.clone(), 1.0)).expect_err("a run-out through stock never generates").to_string();
        assert!(why.contains("wire's run-out near") && why.contains("crosses the stock"), "{side:?}: {why}");
    }
}

/// A 0.5 mm rib 50 mm past the edge, with a 100 mm clearance: the 256
/// run-out samples stand about 0.59 mm apart, so a rib between two of
/// them was stepped over. Each place along the run-out is refused.
#[test]
fn a_rib_thinner_than_one_sample_step_on_the_run_out_line_is_refused() {
    for i in 0..12 {
        let y0 = 100.0 + 0.05 * f64::from(i);
        let rib = stock(Some((0.0, y0, 100.0, y0 + 0.5)));
        let why = wire_contour(&[], &cut_off(), &params(WireSide::Right, rib, 100.0)).expect_err("refused").to_string();
        assert!(why.contains("crosses the stock"), "rib at Y{y0}: {why}");
    }
}

/// The same rib at the threading end (below the plate) is refused too.
#[test]
fn a_rib_on_the_threading_line_is_refused() {
    let rib = stock(Some((0.0, -0.8, 100.0, -0.6)));
    let why = wire_contour(&[], &cut_off(), &params(WireSide::Right, rib, 1.0)).expect_err("refused").to_string();
    assert!(why.contains("crosses the stock"), "{why}");
}

/// A rib that starts closer to the run's end than the kerf offset (0.1 mm
/// past the plate's edge, 0.2 mm wide) is a second body, not the wire's
/// own kerf at the end: it is refused on each side and at both ends.
#[test]
fn a_rib_closer_than_the_kerf_offset_to_the_run_end_is_refused() {
    let past_end = stock(Some((0.0, 50.1, 100.0, 50.3)));
    for side in [WireSide::Right, WireSide::Left, WireSide::Centre] {
        let why = wire_contour(&[], &cut_off(), &params(side, past_end.clone(), 1.0)).expect_err("refused").to_string();
        assert!(why.contains("crosses the stock"), "{side:?}: {why}");
    }
    let before_start = stock(Some((0.0, -0.3, 100.0, -0.1)));
    let why = wire_contour(&[], &cut_off(), &params(WireSide::Right, before_start, 1.0)).expect_err("refused").to_string();
    assert!(why.contains("crosses the stock"), "{why}");
}

/// A rib beside the run-out line (it does not reach X60) changes nothing:
/// the cut-off generates the same path as on the plain plate.
#[test]
fn a_rib_beside_the_run_out_line_still_passes() {
    let plain = wire_contour(&[], &cut_off(), &params(WireSide::Right, stock(None), 1.0)).unwrap();
    let beside = wire_contour(&[], &cut_off(), &params(WireSide::Right, stock(Some((70.0, 50.6, 100.0, 50.8))), 1.0)).unwrap();
    // The run-out's bisection reads a different distance field, so the
    // end points agree to rounding, not to the bit.
    assert_eq!(plain.moves.len(), beside.moves.len());
    for (a, b) in plain.moves.iter().zip(&beside.moves) {
        assert!((a.from.x - b.from.x).abs() < 1e-9 && (a.from.y - b.from.y).abs() < 1e-9, "{a:?} {b:?}");
        assert!((a.to.x - b.to.x).abs() < 1e-9 && (a.to.y - b.to.y).abs() < 1e-9, "{a:?} {b:?}");
    }
    // A slanted plate edge: the wire stands inside the kerf at the run's
    // end (the lead piece) and still runs out.
    let slant = Region::new(vec![Loop::new(vec![Point2::new(0.0, 0.0), Point2::new(100.0, 0.0), Point2::new(100.0, 60.0), Point2::new(0.0, 40.0)]).unwrap()]).unwrap();
    let edge_y = 40.0 + 0.2 * 60.0;
    let run = vec![vec![Point2::new(60.0, 0.0), Point2::new(60.0, edge_y)]];
    for side in [WireSide::Right, WireSide::Left] {
        wire_contour(&[], &run, &params(side, slant.clone(), 1.0)).unwrap_or_else(|e| panic!("{side:?}: {e}"));
    }
}
