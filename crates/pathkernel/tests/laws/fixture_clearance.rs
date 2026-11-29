//! #4554: the clearance from a fixture (a keep-out) is the tool radius,
//! whatever the guide tolerance; and a stock piece that a keep-out strip
//! cuts off has walls on its inner sides, not stock edges.

use super::common::square_region;
use super::guide_kit::{rect, tool, xy, xy_of};
use camcraft_pathkernel::guide::{Family, GuideChoice, GuidePlanner, RowPlanner, RowsChoice};
use camcraft_pathkernel::{Bounds, Loop, MaterialSide, Region, Selection, region};

#[test]
fn row_ends_keep_the_tool_radius_from_a_straight_fixture_face() {
    // A 40 by 30 pocket, a fixture face on x = 30, r 1, tol 0.04: a row
    // end on x = 29.01 would touch the fixture by 0.01 mm.
    let (r, tol) = (1.0, 0.04);
    let fixture = Region::new(vec![Loop::new(rect(30.0, -10.0, 50.0, 40.0)).unwrap()]).unwrap();
    let b = Bounds::new(None, fixture, 0.0, -5.0).unwrap();
    let sel = Selection::face(rect(0.0, 0.0, 40.0, 30.0), vec![]).unwrap();
    let k = region(&sel, MaterialSide::Inside, &b, xy(), tool(r), 0.0).unwrap();
    let g = GuideChoice::Rows(RowsChoice::new(0.0, 1.5, false).unwrap());
    let v = RowPlanner.guide(&k, &g, tol).unwrap();
    let set = v.out().unwrap();
    let rows: Vec<_> = set.curves().iter().filter(|c| c.family() == Family::Row).collect();
    assert!(!rows.is_empty(), "{v:?}");
    for c in rows {
        for q in xy_of(c) {
            assert!(30.0 - q.x >= r - 1e-9, "a row point at x = {} is {} from the fixture", q.x, 30.0 - q.x);
        }
    }
}

#[test]
fn a_stock_split_by_a_keep_out_strip_has_walls_on_its_inner_sides() {
    // A 60 mm stock from (-20, -20); a strip across it from x 8 to 12; the
    // part is a 5 mm square on the left. Each piece of the centre has an
    // inner side on the strip: that side is a wall, so no loop is a stock
    // edge as a whole.
    let strip = Region::new(vec![Loop::new(rect(8.0, -30.0, 12.0, 50.0)).unwrap()]).unwrap();
    let b = Bounds::new(Some(square_region(-20.0, -20.0, 60.0)), strip, 0.0, -5.0).unwrap();
    let sel = Selection::points(rect(-10.0, -10.0, -5.0, -5.0), true).unwrap();
    let k = region(&sel, MaterialSide::Outside, &b, xy(), tool(1.0), 0.0).unwrap();
    let o = k.planar().unwrap();
    let inner = |l: &Loop| l.points().iter().any(|q| (q.x - 7.0).abs() < 1e-6 || (q.x - 13.0).abs() < 1e-6);
    assert!(o.stock_edge().iter().all(|l| !inner(l)), "a loop with an inner side is a stock edge: {:?}", o.stock_edge());
    assert_eq!(o.part_walls().iter().filter(|l| inner(l)).count(), 2);
}
