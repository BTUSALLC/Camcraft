//! The feed-start height of a vertical descent (#4720): the operator
//! chooses where a plunge changes from rapid to feed - the automatic
//! plunge height (the default, every earlier path), an offset above the
//! current material top (zero included), or an absolute Z. A height that
//! asks a rapid into material is refused by name; a height above the
//! descent's start feeds the whole descent; helix and ramp entries keep
//! their own start heights.
//!
//! Gate map (#4720): covers camcraft_motion::feed_start,
//! camcraft_motion::approach, camcraft_motion::machining2d (descent_dive
//! feed_down, pocket, contour_chain).

use camcraft_motion::approach::Approach;
use camcraft_motion::cl::{MoveKind, Toolpath};
use camcraft_motion::entry::Entry3D;
use camcraft_motion::feed_start::{FeedStart, FEED_START_REFUSAL};
use camcraft_motion::geo2d::{Loop, Point2, Region};
use camcraft_motion::links::Links;
use camcraft_motion::machining2d::{contour, contour_along_chain, pocket, ContourParams, Lead, PocketParams, PocketStrategy, Side};
use camcraft_motion::path_picks::PathPicks;

const CLEAR: f64 = 25.0;
const HOP: f64 = 15.0;
const EPS: f64 = 1e-9;

fn rect() -> Region {
    let pts = [(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)];
    Region::new(vec![Loop::new(pts.iter().map(|&(x, y)| Point2::new(x, y)).collect()).unwrap()]).unwrap()
}

fn links(fs: FeedStart) -> Links {
    Links { approach: Approach { feed_start: fs, ..Approach::DEFAULT }, ..Links::PLANAR }
}

/// A pocket 4 mm deep in two 2 mm levels, entered by `entry`.
fn pocket_params(entry: Entry3D, fs: FeedStart) -> PocketParams {
    PocketParams {
        blend_radius: None,
        tool_diameter: 6.0,
        stepover: 2.5,
        stock_to_leave: 0.0,
        clearance_z: CLEAR,
        top_z: 0.0,
        bottom_z: -4.0,
        stepdown: 2.0,
        feed: 500.0,
        plunge_feed: 100.0,
        climb: true,
        strategy: PocketStrategy::Waterline,
        retract_z: Some(HOP),
        entry,
        helix_radius: 1.5,
        optimal_load: camcraft_motion::load::DEFAULT_OPTIMAL_LOAD,
        blend_turns: false,
        links: links(fs),
    }
}

/// An open run cut on its centreline, 4 mm deep in two levels.
fn contour_params(fs: FeedStart) -> ContourParams {
    ContourParams {
        tool_diameter: 6.0,
        stock_to_leave: 0.0,
        clearance_z: CLEAR,
        retract_z: HOP,
        top_z: 0.0,
        bottom_z: -4.0,
        stepdown: 2.0,
        feed: 500.0,
        plunge_feed: 100.0,
        climb: true,
        side: Side::Outside,
        lead: Lead::None,
        tolerance: 0.01,
        tab_count: 0,
        tab_width: 0.0,
        tab_height: 0.0,
        entry: Entry3D::Plunge,
        helix_radius: 1.0,
        blend_turns: false,
        blend_radius: None,
        links: links(fs),
        picks: PathPicks::default(),
    }
}

fn run() -> Vec<Point2> {
    vec![Point2::new(0.0, 0.0), Point2::new(30.0, 0.0), Point2::new(30.0, 20.0)]
}

/// Every plunge as (where the feed starts, where it ends).
fn plunges(t: &Toolpath) -> Vec<(f64, f64)> {
    t.moves.iter().filter(|m| m.kind == MoveKind::Plunge).map(|m| (m.from.z, m.to.z)).collect()
}

fn pocket_ok(entry: Entry3D, fs: FeedStart) -> Toolpath {
    pocket(&rect(), &pocket_params(entry, fs)).unwrap_or_else(|e| panic!("pocket {fs:?}: {e}"))
}

#[test]
fn feed_start_default_is_the_automatic_plunge_height() {
    assert_eq!(Approach::DEFAULT.feed_start, FeedStart::Auto);
    let auto = pocket_ok(Entry3D::Plunge, FeedStart::Auto);
    // The automatic law: a rapid to 2 mm over the material, then the feed.
    let p = plunges(&auto);
    assert!(!p.is_empty(), "the plunge entry plunges");
    assert!((p[0].0 - 2.0).abs() < EPS, "first feed starts 2 mm over the top: {p:?}");
    // An explicit 2 mm offset is the same path, move for move.
    let two = pocket_ok(Entry3D::Plunge, FeedStart::AboveMaterial(2.0));
    assert_eq!(auto.moves, two.moves, "a 2 mm offset is the automatic path");
}

#[test]
fn feed_start_zero_offset_rapids_to_each_levels_material_top() {
    let t = pocket_ok(Entry3D::Plunge, FeedStart::AboveMaterial(0.0));
    let p = plunges(&t);
    let firsts: Vec<_> = p.iter().filter(|(_, to)| (*to + 2.0).abs() < EPS).collect();
    let seconds: Vec<_> = p.iter().filter(|(_, to)| (*to + 4.0).abs() < EPS).collect();
    assert!(!firsts.is_empty() && !seconds.is_empty(), "both levels plunge: {p:?}");
    // Level 1: the material top is the top of the cut, Z 0.
    assert!(firsts.iter().all(|(from, _)| from.abs() < EPS), "level 1 feeds from Z 0: {p:?}");
    // Level 2: the material top is the floor of level 1, Z -2.
    assert!(seconds.iter().all(|(from, _)| (*from + 2.0).abs() < EPS), "level 2 feeds from Z -2: {p:?}");
}

#[test]
fn feed_start_absolute_z_is_where_every_plunge_feeds_from() {
    let t = pocket_ok(Entry3D::Plunge, FeedStart::AbsoluteZ(1.0));
    let p = plunges(&t);
    assert!(p.len() >= 2, "{p:?}");
    assert!(p.iter().all(|(from, _)| (from - 1.0).abs() < EPS), "every plunge feeds from Z 1: {p:?}");
}

#[test]
fn feed_start_above_the_descent_start_feeds_the_whole_descent() {
    let t = pocket_ok(Entry3D::Plunge, FeedStart::AbsoluteZ(CLEAR + 10.0));
    let p = plunges(&t);
    assert!(!p.is_empty());
    // No rapid stops under the plane the tool stands at: each plunge
    // starts on the traverse plane it came down from.
    for (i, m) in t.moves.iter().enumerate().filter(|(_, m)| m.kind == MoveKind::Plunge) {
        let before = t.moves[..i].iter().rev().find(|q| q.kind == MoveKind::Rapid).expect("a rapid before");
        assert!(before.to.z >= HOP - EPS, "plunge {i} starts at Z {} after a rapid to Z {}", m.from.z, before.to.z);
    }
}

#[test]
fn feed_start_below_the_material_top_is_refused_by_name() {
    let e = pocket(&rect(), &pocket_params(Entry3D::Plunge, FeedStart::AbsoluteZ(-1.0)))
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(e.contains(FEED_START_REFUSAL), "pocket: {e}");
    assert!(e.contains("Z -1.000") && e.contains("Z 0.000"), "names the heights: {e}");
    let e = contour_along_chain(&run(), &contour_params(FeedStart::AbsoluteZ(-1.0)))
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(e.contains(FEED_START_REFUSAL), "contour: {e}");
}

#[test]
fn feed_start_open_contour_zero_offset_feeds_from_the_material_top() {
    // Auto: the open chain feeds down from its lift plane, as it always has.
    let auto = contour_along_chain(&run(), &contour_params(FeedStart::Auto)).expect("auto");
    let p = plunges(&auto);
    assert_eq!(p.len(), 2, "the open run plunges once per level: {p:?}");
    assert!(p.iter().all(|(from, _)| (from - CLEAR).abs() < EPS), "auto: {p:?}");
    let zero = contour_along_chain(&run(), &contour_params(FeedStart::AboveMaterial(0.0))).expect("zero");
    let p = plunges(&zero);
    assert_eq!(p.len(), 2);
    assert!(p.iter().all(|(from, _)| from.abs() < EPS), "zero offset: {p:?}");
    let abs = contour_along_chain(&run(), &contour_params(FeedStart::AbsoluteZ(0.5))).expect("abs");
    assert!(plunges(&abs).iter().all(|(from, _)| (from - 0.5).abs() < EPS), "absolute: {:?}", plunges(&abs));
}

#[test]
fn feed_start_closed_contour_zero_offset_feeds_from_the_material_top() {
    let mut p = contour_params(FeedStart::AboveMaterial(0.0));
    p.lead = Lead::Perpendicular { length: 4.0 };
    let t = contour(&rect(), &p).expect("closed contour");
    let pl = plunges(&t);
    assert!(!pl.is_empty(), "the closed contour plunges: {pl:?}");
    assert!(pl.iter().all(|(from, _)| from.abs() < EPS), "zero offset: {pl:?}");
    p.links.approach.feed_start = FeedStart::AbsoluteZ(-1.0);
    let e = contour(&rect(), &p).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(e.contains(FEED_START_REFUSAL), "closed contour: {e}");
}

/// The descents that are not vertical plunges: helix turns and ramp legs.
fn shaped_descents(t: &Toolpath) -> Vec<camcraft_motion::cl::Move> {
    t.moves.iter().filter(|m| m.kind != MoveKind::Plunge && m.kind != MoveKind::Rapid && m.to.z < m.from.z).copied().collect()
}

#[test]
fn feed_start_leaves_helix_and_ramp_entries_unchanged() {
    // The helix fits this pocket: its whole path is unchanged.
    let auto = pocket_ok(Entry3D::Helix, FeedStart::Auto);
    assert!(!shaped_descents(&auto).is_empty(), "the helix descends by turns");
    for fs in [FeedStart::AboveMaterial(0.0), FeedStart::AbsoluteZ(1.0)] {
        assert_eq!(auto.moves, pocket_ok(Entry3D::Helix, fs).moves, "helix with {fs:?}");
    }
    // Ramp legs keep their own start heights; only a vertical plunge
    // that stands in follows the feed start.
    let auto = pocket_ok(Entry3D::Ramp, FeedStart::Auto);
    for fs in [FeedStart::AboveMaterial(0.0), FeedStart::AbsoluteZ(1.0)] {
        assert_eq!(shaped_descents(&auto), shaped_descents(&pocket_ok(Entry3D::Ramp, fs)), "ramp with {fs:?}");
    }
}

#[test]
fn feed_start_bad_values_are_refused_at_the_door() {
    for fs in [FeedStart::AboveMaterial(-0.5), FeedStart::AboveMaterial(f64::NAN), FeedStart::AbsoluteZ(f64::INFINITY)] {
        let a = Approach { feed_start: fs, ..Approach::DEFAULT };
        assert!(a.validate().is_err_and(|e| e.contains("feed-start")), "{fs:?}");
    }
    let a = Approach { feed_start: FeedStart::AbsoluteZ(-30.0), ..Approach::DEFAULT };
    assert_eq!(a.validate(), Ok(()), "a low absolute Z is judged at generation, against the material");
}
