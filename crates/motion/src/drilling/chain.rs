//! Provenance: original split of coaxial wall chains at enclosed cavities, from straight-tool
//! reach (a tool fed along the axis passes no wall narrower than the walls it came through), for #5186.

use super::cylinder::{cmp64, hypot};
use super::recognize::{Found, FIT_TOL, MERGE_DXY};

/// Where each coaxial wall component goes after the cavity split.
pub(super) struct Runs {
    /// The run of each component; `None` for an enclosed cavity wall.
    pub(super) id: Vec<Option<usize>>,
    /// For each run: (air beyond its low end, air beyond its high end).
    pub(super) air: Vec<(bool, bool)>,
}

/// Two components on one axis line whose spans touch or overlap.
fn touches(a: &Found, b: &Found) -> bool {
    hypot(a.cu - b.cu, a.cv - b.cv) <= MERGE_DXY
        && a.smin <= b.smax + 1e-6
        && b.smin <= a.smax + 1e-6
}

/// Split each chain of touching coaxial walls where a wall is wider
/// than a wall on each side of it. A straight tool enters a hole from
/// one end and passes only walls no narrower than those before it, so
/// such a wall is reached from neither end: it is an enclosed cavity
/// (#5186), not a counterbore. A counterbore at either end is reached
/// from its own end and stays in the run, so a stepped hole folds as
/// before. The runs on the two sides of a cavity are separate holes.
pub(super) fn split(found: &[Found]) -> Runs {
    let n = found.len();
    let mut id = vec![None; n];
    let mut air: Vec<(bool, bool)> = Vec::new();
    let mut seen = vec![false; n];
    for start in 0..n {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut chain = vec![start];
        let mut k = 0;
        while k < chain.len() {
            let a = found[chain[k]];
            for j in 0..n {
                if !seen[j] && touches(&a, &found[j]) {
                    seen[j] = true;
                    chain.push(j);
                }
            }
            k += 1;
        }
        // From the high end to the low end of the axis.
        chain.sort_by(|&a, &b| {
            cmp64(found[b].smax, found[a].smax).then(cmp64(found[b].smin, found[a].smin))
        });
        let r: Vec<f64> = chain.iter().map(|&i| found[i].rad).collect();
        let m = r.len();
        // Narrowest wall strictly before / after each position.
        let mut before = vec![f64::INFINITY; m];
        for k in 1..m {
            before[k] = before[k - 1].min(r[k - 1]);
        }
        let mut after = vec![f64::INFINITY; m];
        for k in (0..m.saturating_sub(1)).rev() {
            after[k] = after[k + 1].min(r[k + 1]);
        }
        let mut current: Option<usize> = None;
        let mut air_high = false;
        for k in 0..m {
            // An end wall has an infinite neighbour bound, so it is
            // never a cavity: the cavity is always between two runs.
            if r[k] > before[k] + FIT_TOL && r[k] > after[k] + FIT_TOL {
                if let Some(run) = current.take() {
                    air[run].0 = true;
                }
                air_high = true;
                continue;
            }
            let run = match current {
                Some(run) => run,
                None => {
                    air.push((false, air_high));
                    air_high = false;
                    current = Some(air.len() - 1);
                    air.len() - 1
                }
            };
            id[chain[k]] = Some(run);
        }
    }
    Runs { id, air }
}
