//! #1973 (review of #5105): the turning chain's track is the program as
//! the simultaneous post runs it. The post's own solver, seeded and set
//! as the non-RTCP AC trunnion pass sets it, gives the joints of every
//! stretch - C included where the pose stands on the C line, where the
//! post keeps the C it holds (or turns it there before A tilts). Every
//! stretch whose joints move the work off its home is judged in the
//! machine frame, an inverted (-Z) pose among them.
//! Provenance: our own tests over the invented trunnion of
//! `ac_trunnion_swing` (round numbers, vendor "Camcraft"); rigid motion
//! about fixed lines.
//!
//! Gate map (M4.4): covers app::fixture (chain_turning, turning_chain_of), app::fixture_struck (path_hits), camcraft-post kinematics::chain.

use camcraft_app::cl::{Move, MoveKind, Toolpath};
use camcraft_app::fixture_chain::{chain_of, ChainMachine, ChainRead, Posting};
use camcraft_app::geometry::Point3;
use camcraft_app::machine::Machine;
use camcraft_app::tools::ToolGeom;
use camcraft_app::fixture::FixtureBox;
use camcraft_app::verify::{TurningChain, Warning, Workholding};
use camcraft_post::kinematics::{forward_part, solve_path_from, MachinePose, PathMove, PathOptions, SolvedMove};

use crate::ac_trunnion_swing::machine;

/// The tool: 6 mm, 100 mm from nose to tip, a 20 mm holder.
fn tool() -> ToolGeom {
    ToolGeom {
        radius: 3.0,
        nose_radius: 0.0,
        flute_len: 15.0,
        shank_radius: 3.0,
        shank_len: 35.0,
        holder_radius: 10.0,
        holder_len: 50.0,
    }
}

/// The test trunnion (A line 40 mm over the platter) with A's travel `lo..hi`.
fn trunnion(lo: f64, hi: f64) -> Box<ChainMachine> {
    let mut m: Machine = machine(300.0, Some([0.0, 0.0, -40.0]));
    for a in m.axes.iter_mut().filter(|a| a.name == "A") {
        a.travel = Some((lo, hi));
    }
    let ChainRead::Chain(cm) = chain_of(&m) else { panic!("a chain") };
    cm
}

/// The post's own solution of `path` (WCS origin at the world origin):
/// the moves as the non-RTCP AC trunnion pass builds them, solved with
/// its options from `seed` (None: the program's first section).
fn posted(cm: &ChainMachine, path: &Toolpath, seed: Option<MachinePose>) -> Vec<SolvedMove> {
    let mut moves = Vec::new();
    let mut prev: Option<([f64; 3], [f64; 3])> = seed.map(|m| {
        let p = forward_part(&cm.cfg, m).expect("the seed's part pose");
        (p.tip, p.axis)
    });
    for m in &path.moves {
        let now = ([m.to.x, m.to.y, m.to.z], m.axis.unwrap_or([0.0, 0.0, 1.0]));
        let from = prev.unwrap_or(now);
        moves.push(PathMove {
            kind: m.kind,
            from_tip: from.0,
            to_tip: now.0,
            from_axis: from.1,
            to_axis: now.1,
            feed: m.feed,
            safe_retract: false,
        });
        prev = Some(now);
    }
    let opts = PathOptions { subdivide_rapids: true, ..PathOptions::default() };
    solve_path_from(&cm.cfg, seed, &moves, &opts).expect("the post solves the path")
}

fn hits(path: &Toolpath, chain: &TurningChain, fixed: &[FixtureBox]) -> Vec<usize> {
    let geom = tool();
    let holder = camcraft_app::tool_body::stack(&geom, None);
    let wh = Workholding { turning: &[], fixed, axis: None, chain: Some(chain) };
    camcraft_app::fixture_struck::path_hits(path, (&geom, &holder), &wh, None, &[])
        .into_iter()
        .filter_map(|w| match w {
            Warning::FixtureHit { at, .. } => Some(at),
            _ => None,
        })
        .collect()
}

fn cube(c: Point3, half: f64) -> FixtureBox {
    FixtureBox { min: Point3::new(c.x - half, c.y - half, c.z - half), max: Point3::new(c.x + half, c.y + half, c.z + half) }
}

#[test]
fn the_track_turns_c_where_the_post_turns_it_on_the_c_line() {
    // A travel 0..120: the tilt toward +Y needs C half a turn round, and
    // the post turns C with the tool on the C line before A tilts.
    let cm = trunnion(0.0, 120.0);
    let tip = Point3::new(80.0, 0.0, 100.0);
    let lean = [0.0, 0.5, 0.866_025_403_784_438_6];
    let path = Toolpath::new(vec![
        Move::new(MoveKind::Rapid, tip, tip, None).with_axis([0.0, 0.0, 1.0]),
        Move::new(MoveKind::Feed, tip, tip, Some(300.0)).with_axis(lean),
    ]);
    let chain = camcraft_app::fixture::chain_turning(&cm, &path, [0.0; 3], Posting::Simultaneous { seed: None });
    let solved = posted(&cm, &path, None);
    // The stretches of the lean, joint for joint, are the post's.
    let ours: Vec<[f64; 2]> = chain.track.iter().filter(|s| s.at == 1).flat_map(|s| s.joints.clone()).map(|j| [j[0], j[1]]).collect();
    let post: Vec<[f64; 2]> = solved
        .iter()
        .filter(|s| s.source_index == 1)
        .flat_map(|s| [s.from, s.to])
        .map(|p| [cm.physical(0, p.a_deg), cm.physical(1, p.c_deg)])
        .collect();
    let spin = solved
        .iter()
        .filter(|s| s.source_index == 1)
        .map(|s| (s.to.c_deg - s.from.c_deg).abs())
        .fold(0.0, f64::max);
    assert!(spin > 0.0, "the post turns C on the lean: {solved:?}");
    assert_eq!(ours.len(), post.len(), "one stretch for each of the post's");
    for (k, (o, p)) in ours.iter().zip(&post).enumerate() {
        assert!((o[0] - p[0]).abs() < 1e-9 && (o[1] - p[1]).abs() < 1e-9, "stretch end {k}: {o:?} vs the post's {p:?}");
    }
    // Fixed steel where the holder stands half way round the C turn,
    // with A still at its home: struck on the post's track.
    let s = solved
        .iter()
        .filter(|s| s.source_index == 1 && s.from.a_deg.abs() < 1e-9 && s.to.a_deg.abs() < 1e-9)
        .max_by(|x, y| (x.to.c_deg - x.from.c_deg).abs().total_cmp(&(y.to.c_deg - y.from.c_deg).abs()))
        .expect("a C turn at A home");
    let mid = [cm.physical(0, 0.0), cm.physical(1, 0.5 * (s.from.c_deg + s.to.c_deg))];
    let at = chain.place(&mid, tip).expect("placed");
    let steel = cube(Point3::new(at.x, at.y, at.z + 80.0), 2.0);
    assert_eq!(hits(&path, &chain, &[steel]), vec![1], "the holder meets the steel on the C turn");
}

#[test]
fn an_inverted_tool_axis_is_judged_where_the_trunnion_puts_it() {
    // A travel -180..180: a -Z tool axis is the work turned over on A.
    let cm = trunnion(-180.0, 180.0);
    let (p0, p1) = (Point3::new(-10.0, 30.0, 20.0), Point3::new(10.0, 30.0, 20.0));
    let down = [0.0, 0.0, -1.0];
    let path = Toolpath::new(vec![
        Move::new(MoveKind::Rapid, p0, p0, None).with_axis(down),
        Move::new(MoveKind::Feed, p0, p1, Some(300.0)).with_axis(down),
    ]);
    let chain = camcraft_app::fixture::chain_turning(&cm, &path, [0.0; 3], Posting::Simultaneous { seed: None });
    let solved = posted(&cm, &path, None);
    assert!(solved.iter().all(|s| (s.to.a_deg.abs() - 180.0).abs() < 1e-6), "the post turns A over: {solved:?}");
    assert!(chain.track.iter().any(|s| s.at == 1), "the turned-over feed is tracked");
    // The A line is 40 mm over the platter: the work turned over stands
    // the cut at Y-30 Z60 with the holder rising over it.
    let steel = FixtureBox { min: Point3::new(-5.0, -32.0, 100.0), max: Point3::new(5.0, -28.0, 105.0) };
    assert_eq!(hits(&path, &chain, &[steel]), vec![1], "the holder meets the steel over the turned work");
}

#[test]
fn a_section_after_a_simultaneous_one_starts_from_the_pose_it_left() {
    // The pass seeds each simultaneous section with the pose the one
    // before ended at: here C at -90 with A home. The next section's
    // track starts from there and is the pass's own, stretch for stretch.
    let cm = trunnion(0.0, 120.0);
    let tip = Point3::new(80.0, 0.0, 100.0);
    let lean = [0.0, 0.5, 0.866_025_403_784_438_6];
    let first = Toolpath::new(vec![Move::new(MoveKind::Rapid, tip, tip, None).with_axis([0.0, 0.0, 1.0])]);
    let seed = MachinePose { c_deg: -90.0, ..posted(&cm, &first, None).last().expect("solved").to };
    let path = Toolpath::new(vec![
        Move::new(MoveKind::Rapid, tip, tip, None).with_axis([0.0, 0.0, 1.0]),
        Move::new(MoveKind::Feed, tip, tip, Some(300.0)).with_axis(lean),
    ]);
    let track = cm.track(&path, [0.0; 3], Posting::Simultaneous { seed: Some(seed) }).expect("tracked");
    let post = posted(&cm, &path, Some(seed));
    let first_c = track.stretches.first().map(|s| s.joints[0][1]).expect("a stretch off home");
    assert!((first_c - cm.physical(1, -90.0)).abs() < 1e-9, "the track starts at the seed's C: {first_c}");
    let ours: Vec<[[f64; 2]; 2]> = track.stretches.iter().map(|s| s.joints).collect();
    let theirs: Vec<[[f64; 2]; 2]> = post
        .iter()
        .map(|s| [[cm.physical(0, s.from.a_deg), cm.physical(1, s.from.c_deg)], [cm.physical(0, s.to.a_deg), cm.physical(1, s.to.c_deg)]])
        .collect();
    assert_eq!(ours, theirs, "the pass's stretches from the seed");
    assert_eq!(track.end, post.last().map(|s| s.to), "the next seed is where the pass ends");
}
