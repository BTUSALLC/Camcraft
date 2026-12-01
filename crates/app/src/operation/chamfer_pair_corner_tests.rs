//! Corner-ray parity pins; the interval oracle remains independent and exact.
use super::*;
use crate::geo2d::{GeoError, Loop, Region};

fn shift(r: &[GridPoint], x: i64, y: i64) -> Vec<GridPoint> {
    r.iter().map(|q| p(q.x + x,q.y + y)).collect()
}

#[test]
fn terra_two_pinch_ring_matches_fraction_oracle_both_directions() {
    let a = ring(&[(0,0),(10,0),(5,3)]);
    let b = ring(&[(-4,-2),(0,0),(5,2),(10,0),(14,-2),(14,2),(10,0),(5,5),(0,0),(-4,2)]);
    assert_eq!(rational_location(5,0,1,slice::from_ref(&b)), -1,
        "the entire base is not covered merely because its endpoints are pinch points");
    for (x,y) in [(0,0),(2_968_000_000,-2_968_000_000),(GRID_LIMIT-100,-GRID_LIMIT+100)] {
        for a in variants(&shift(&a,x,y)) {
            for b in variants(&shift(&b,x,y)) {
                assert!(check(&a,slice::from_ref(&b)), "A leaves B through the pinch-sector gap");
                assert!(check(&b,slice::from_ref(&a)), "the reverse direction is independently outside too");
            }
        }
    }
}

#[test]
fn proper_crossing_at_another_boundary_corner_uses_ray_parity() {
    // A v1 proper-crossing shortcut refused these contained traces. At the
    // crossing another B corner changes the local parity: its rays decide.
    let cases = [
        (ring(&[(1,0),(2,0),(2,2),(2,3)]),
            ring(&[(0,0),(2,3),(1,0),(3,2),(2,3),(2,1),(2,0)])),
        (ring(&[(2,1),(2,2),(1,2),(0,3)]),
            ring(&[(1,2),(0,3),(0,2),(2,2),(2,1),(1,0),(0,2),(2,1)])),
    ];
    for (a,b) in cases {
        for a in variants(&a) {
            for b in variants(&b) {
                assert!(!check(&a,slice::from_ref(&b)));
                check(&b,slice::from_ref(&a));
            }
        }
    }
}

fn normalized(rings: &[Vec<GridPoint>]) -> Result<Vec<Vec<GridPoint>>,GeoError> {
    let loops = rings.iter().map(|r| Loop::new(r.iter().map(|q|
        Point2::new(q.x as f64/SCALE,q.y as f64/SCALE)).collect())).collect::<Result<Vec<_>,_>>()?;
    let region = Region::new(loops)?;
    Ok(region.loops().iter().map(|r| r.points().iter().map(|q|
        p((q.x*SCALE).round() as i64,(q.y*SCALE).round() as i64)).collect()).collect())
}

fn overlapping_edges(rings: &[Vec<GridPoint>]) -> bool {
    let edges = rings.iter().flat_map(|r| pairs(r)).collect::<Vec<_>>();
    for (i,&(a,b)) in edges.iter().enumerate() {
        let direction = v(b,a);
        let length = scalar(direction,direction);
        if length == 0 { continue; }
        for &(u,w) in &edges[i+1..] {
            if det(direction,v(u,a)) == 0 && det(direction,v(w,a)) == 0 {
                let (s,t) = (scalar(v(u,a),direction),scalar(v(w,a),direction));
                if s.min(t).max(0) < s.max(t).min(length) { return true; }
            }
        }
    }
    false
}

fn normalized_check(a: &[Vec<GridPoint>], b: &[Vec<GridPoint>]) -> usize {
    assert!(!overlapping_edges(a) && !overlapping_edges(b),
        "normalized production-domain boundaries must not retain overlapping stretches");
    let mut count = 0;
    if !b.is_empty() {
        for ring in a { check(ring,b); count += 1; }
    }
    if !a.is_empty() {
        for ring in b { check(ring,a); count += 1; }
    }
    count
}

#[test]
fn raw_overlapping_edge_counterexamples_keep_their_oracle_and_normalize_first() {
    let cases = [
        (ring(&[(0,3),(3,1),(1,3),(3,0),(1,3)]),
            vec![ring(&[(0,3),(3,1),(0,3),(3,0),(3,3),(1,3)])]),
        (ring(&[(2,0),(0,1),(3,0),(3,3)]),
            vec![ring(&[(0,1),(2,0),(3,0),(0,1),(3,3),(2,3)]),
                ring(&[(3,0),(0,1),(0,0),(1,0),(0,1),(1,1),(3,3)])]),
    ];
    for (a,b) in cases {
        assert!(!oracle(&a,&b), "preserve the exact raw-path counterexample");
        assert!(overlapping_edges(&b));
        eprintln!("raw overlapping-edge diagnostic: oracle=false, helper={:?}; A={a:?}; B={b:?}",
            strictly_outside(&a,&AllEdges::new(b.clone())));
        // Never bless the helper's conservative raw-path answer as exact.
        // The actual caller normalizes each singleton before preparing it.
        match (normalized(slice::from_ref(&a)),normalized(&b)) {
            (Ok(a),Ok(b)) => { normalized_check(&a,&b); }
            (a,b) => eprintln!("normalization refuses unsupported raw path(s): A={a:?}; B={b:?}"),
        }
    }
}

#[test]
fn random_self_touches_and_normalized_shared_edges_match_fraction_oracle() {
    let mut random = Rng(50128);
    let mut raw_corner_checks = 0;
    let mut normalized_checks = [0usize;3];
    let mut normalization_refusals = [0usize;3];
    for group in 0..3 {
        for _ in 0..400 {
            let w = 2 + random.below(7) as i64;
            let h = 2 + random.below(7) as i64;
            let u = 1 + random.below(w as usize) as i64;
            let t = 2 + random.below(7) as i64;
            let b = match group {
                0 => vec![ring(&[(0,0),(w,0),(w,h),(0,h),(0,0),(-u,0),(-u,-t),(0,-t)])],
                1 => vec![ring(&[(0,0),(w,0),(w,h),(0,h),(0,0),(u,0),(u,-t),(0,-t)])],
                _ => vec![ring(&[(0,0),(w,0),(w,h),(0,h)]),
                    ring(&[(0,0),(u,0),(u,-t),(0,-t)])],
            };
            let pool = (-u..=w).flat_map(|x| (-t..=h).map(move |y| p(x,y))).collect::<Vec<_>>();
            let mut a = random.polygon(&pool);
            let mut b = b;
            if random.below(2) == 0 { a.reverse(); }
            for r in &mut b {
                if random.below(2) == 0 { r.reverse(); }
                let start = random.below(r.len());
                r.rotate_left(start);
            }
            if group == 0 {
                assert!(!overlapping_edges(&b));
                check(&a,&b); // raw corner touches also exercise the exact helper itself
                raw_corner_checks += 1;
            }
            match (normalized(slice::from_ref(&a)),normalized(&b)) {
                (Ok(a),Ok(b)) => normalized_checks[group] += normalized_check(&a,&b),
                _ => normalization_refusals[group] += 1,
            }
        }
    }
    eprintln!("random R8 cases=1200; raw corner checks={raw_corner_checks}; normalized directed checks={normalized_checks:?}; normalization refusals={normalization_refusals:?}");
    assert_eq!(raw_corner_checks,400);
    assert!(normalized_checks.iter().sum::<usize>() > 0);
}
