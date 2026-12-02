//! How far a solidcore-tess plan's triangles stand off the exact surfaces
//! (M12.1, #940, #1029): sampled at the 15 barycentric points per triangle AND
//! certified continuously between samples by [`crate::mesh_bound`].
//! Provenance: our own design. Barycentric sampling is textbook (Farin, "Curves
//! and Surfaces for CAGD"); closed-form analytic distances are standard
//! analytic geometry; continuous upper bounds and Gauss-Newton projection use
//! solidcore's public evaluator (`EvalSurface`, `uv::project_with`) and
//! [`crate::mesh_bound`]. No HSMWorks material consulted.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use rayon::prelude::*;
use solidcore::eval::plan::uv;
use solidcore::kernel::CancelToken;
use solidcore_record::brep;
use solidcore_tess::{EvalSurface, FacePlan, TessPlan};

use crate::P3;
pub use crate::mesh_distance::analytic_distance;
use crate::mesh_bound::{analytic_is_exact, analytic_tri_bound, norm, parametric_eps, project_sample, sub};

/// Divisions per triangle side of the barycentric sampling grid: 4 gives
/// 15 points per triangle - the corners, three points on each side
/// (quarters and middle) and three inside.
pub const SAMPLE_DIVISIONS: usize = 4;

/// Maximum recursive 4-way sub-triangle refinement depth beyond `N = 4`
/// for [`measure`] (`N = 4 -> 8 -> 16 -> 32`).
const MAX_REFINE_DEPTH: u8 = 3;

/// [`measure_within`] refines a sub-triangle until its bound is inside the
/// tolerance (#917): at most this deep (`N = 4 * 2^12`), and at most
/// [`MAX_REFINE_SAMPLES`] new samples for one plan. Past either cap the
/// bound found so far is the judged one: never smaller than the truth.
const MAX_ADAPTIVE_DEPTH: u8 = 12;

/// The most samples [`measure_within`] adds by refinement for one plan.
pub const MAX_REFINE_SAMPLES: usize = 1 << 21;

/// What [`measure`] / [`measure_within`] found. Every distance in millimetres.
///
/// MEASURED:
/// - `parametric`: `|S(u, v) - T(u, v)|` at each sample's interpolated `(u, v)`.
/// - `analytic`: closed-form continuous upper bound to the untrimmed analytic
///   surface over every triangle of an analytic face.
/// - `projected`: certified continuous upper bound to the orthogonally
///   projected footpoint on spline and revolved faces (`faces_without_analytic`).
///
/// JUDGED (`gated`, held against `largest()`): `analytic` on analytic faces,
/// `projected` elsewhere, proven everywhere inside each triangle.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Deviation {
    /// Largest `parametric` distance over evaluated samples.
    pub parametric: f64,
    /// Largest continuous `analytic` distance bound over analytic faces.
    pub analytic: f64,
    /// Largest continuous `projected` distance bound over non-analytic faces.
    pub projected: f64,
    /// Largest judged distance bound (see above): what the tolerance binds.
    pub gated: f64,
    /// The record face of the largest judged distance bound.
    pub worst_face: Option<u32>,
    /// Sample points measured.
    pub samples: usize,
    /// Faces with triangles measured against an analytic surface.
    pub faces_analytic: usize,
    /// Faces with triangles measured by projection onto the plan surface.
    pub faces_without_analytic: usize,
}

impl Deviation {
    /// The judged continuous deviation upper bound: what the tolerance is held against.
    #[must_use]
    pub fn largest(&self) -> f64 {
        self.gated
    }
}

/// Why a face's triangles could not be measured.
#[derive(Debug, Clone, PartialEq)]
pub enum Unmeasured {
    /// The face's triangles have no surface to evaluate.
    NoSurface { face: u32 },
    /// The surface has no point at a sample's parameters, or projection failed.
    NoPoint { face: u32, uv: [f64; 2] },
    /// A triangle names a node the face does not have.
    BadIndex { face: u32 },
    /// The caller's time bound.
    Cancelled,
}

#[derive(Clone, Copy)]
struct SamplePt {
    p: P3,
    q: [f64; 2],
    d: f64,
    exact: bool,
}

fn point(s: &EvalSurface, uv_in: [f64; 2]) -> Option<P3> {
    let (p, _, _) = s.derivs(uv_in[0], uv_in[1])?;
    let p = [p.x, p.y, p.z];
    p.iter().all(|c| c.is_finite()).then_some(p)
}
/// Measures every triangle of `plan` (see [`Deviation`]), adaptively tightening
/// between-sample continuous bounds up to `N = 32`.
pub fn measure(plan: &TessPlan, record: &brep::Brep, stop: &CancelToken) -> Result<Deviation, Unmeasured> {
    measure_inner(plan, record, None, None, stop)
}

/// Measures every triangle of `plan`, refining sub-triangles only where needed
/// to decide whether the continuous deviation stays within `tol_mm`.
pub fn measure_within(plan: &TessPlan, record: &brep::Brep, tol_mm: f64, stop: &CancelToken) -> Result<Deviation, Unmeasured> {
    measure_inner(plan, record, Some(tol_mm), None, stop)
}

/// The probe's stop rule (#4632): the exact final acceptance expression,
/// `bound + snap > tol`. The caller adds `snap` to `largest()` before it
/// judges, so this predicate and that test agree bit for bit: a stopped
/// probe always makes `judged > tol`, and the replan or refusal branch is
/// never skipped for a partial sweep. Exposed so the rounding-boundary pin
/// uses the production expression, not a copy of it.
#[must_use]
pub fn probe_is_over(bound: f64, tol: f64, snap: f64) -> bool {
    bound + snap > tol
}

/// The probe's stop data, carried through the sweep.
#[derive(Clone, Copy)]
struct ProbeStop {
    tol: f64,
    snap: f64,
}

impl ProbeStop {
    fn is_over(self, bound: f64) -> bool {
        probe_is_over(bound, self.tol, self.snap)
    }
}

/// [`measure_within`], stopping as soon as the exact final acceptance
/// expression holds for a certified bound: `bound + snap_mm > tol_mm`
/// (#4200, #4632). `snap_mm` is the weld snap the caller adds before it
/// judges; `probe_is_over` keeps this test and that addition in step. The
/// caller only needs the boolean "the judged deviation is past the
/// tolerance", and a partial sweep decides that. The [`Deviation`] is then
/// a partial one: `largest()` is a lower bound of the full figure, and
/// every judged test on it gives the full sweep's side. A sweep that never
/// stops is byte-identical to [`measure_within`].
pub fn measure_probe(plan: &TessPlan, record: &brep::Brep, tol_mm: f64, snap_mm: f64, stop: &CancelToken) -> Result<Deviation, Unmeasured> {
    measure_inner(plan, record, Some(tol_mm), Some(ProbeStop { tol: tol_mm, snap: snap_mm }), stop)
}

fn measure_inner(plan: &TessPlan, record: &brep::Brep, tol_mm: Option<f64>, probe: Option<ProbeStop>, stop: &CancelToken) -> Result<Deviation, Unmeasured> {
    // The sweep is parallel over faces (#4200). The refinement budget is
    // the serial cap, one shared atomic: a split reserves 3 samples from
    // it. As long as the plan's total refinement demand is under
    // [`MAX_REFINE_SAMPLES`] - every sweep so far - every reservation the
    // serial sweep granted is granted here, every refine decision is the
    // serial one, and the fold below sees the serial per-face values.
    // Past the cap the parallel sweep starves an arbitrary subset of faces
    // where the serial one starves the last ones; the judged value stays a
    // certified upper bound either way (a starved face keeps its parent
    // triangle's looser bound, never a smaller one). A per-face slice
    // would not have this property: it shrinks every face's allowance
    // below what the serial cap grants, loosening bounds on sweeps that
    // never touch the cap.
    let budget = AtomicUsize::new(MAX_REFINE_SAMPLES);
    // The probe's cross-face stop (#4632). A face's own gate trips the
    // acceptance expression exactly when the serial sweep's cumulative
    // check does (`gated` is the max of the per-face gates), so the flag
    // is the serial break condition: faces that have not started skip,
    // and faces in flight stop at `face`'s periodic checkpoint, as the
    // serial sweep never starts the faces past its break. A soft-stopped
    // face's partial bounds are certified, and the caller judges the
    // exact expression on the partial figure (#4632).
    let over = AtomicBool::new(false);
    // The probe flag only rides probe sweeps; a full sweep never reads it.
    let sweep = Sweep {
        tol_mm,
        probe,
        over: probe.is_some().then_some(&over),
        budget: &budget,
        stop,
    };
    let one = |f: &FacePlan| -> Result<Option<FaceOut>, Unmeasured> {
        if stop.is_cancelled() {
            return Err(Unmeasured::Cancelled);
        }
        if f.triangles.is_empty() {
            return Ok(None);
        }
        if over.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let analytic = record.faces.get(f.face as usize).map(|rf| &rf.surface);
        let has_analytic = analytic.is_some_and(|s| analytic_distance(s, [0.0; 3]).is_some());
        let s = f
            .surface
            .and_then(|i| plan.surfaces.get(i as usize))
            .ok_or(Unmeasured::NoSurface { face: f.face })?;
        let (p, a, r, g, n, stopped) = face(f, s, analytic.filter(|_| has_analytic), &sweep)?;
        if stopped {
            over.store(true, Ordering::Relaxed);
        }
        Ok(Some(FaceOut { face: f.face, p, a, r, g, n, analytic: has_analytic }))
    };
    let run = || plan.faces.par_iter().map(&one).collect::<Result<Vec<_>, Unmeasured>>();
    let results = if plan.faces.len() > 1 {
        match sweep_pool() {
            Some(pool) => pool.install(run),
            None => run(),
        }
    } else {
        plan.faces.iter().map(&one).collect::<Result<Vec<_>, Unmeasured>>()
    };
    let results = match results {
        Ok(results) => results,
        Err(e) => {
            // The parallel sweep races faces; when it was cancelled, that
            // is the finding to report, not an error some other face won
            // the race with.
            if stop.is_cancelled() {
                return Err(Unmeasured::Cancelled);
            }
            return Err(e);
        }
    };
    // The serial fold, over the faces in plan order (rayon's collect keeps
    // it): the maxima are associative, and the worst-face tie-break is the
    // serial one - the first face with the strictly largest gate.
    let mut out = Deviation::default();
    let mut worst = (0.0_f64, None);
    for r in results.into_iter().flatten() {
        out.parametric = out.parametric.max(r.p);
        out.analytic = out.analytic.max(r.a);
        out.projected = out.projected.max(r.r);
        out.samples = out.samples.saturating_add(r.n);
        out.gated = out.gated.max(r.g);
        if r.analytic {
            out.faces_analytic += 1;
        } else {
            out.faces_without_analytic += 1;
        }
        if r.g > worst.0 || worst.1.is_none() {
            worst = (r.g, Some(r.face));
        }
    }
    out.worst_face = worst.1;
    Ok(out)
}

/// One measured face's contribution to [`measure_inner`]'s fold.
struct FaceOut {
    face: u32,
    p: f64,
    a: f64,
    r: f64,
    g: f64,
    n: usize,
    analytic: bool,
}

/// The sweep's worker pool. The kernel's evaluator and its projections
/// recurse (this file's `face` and `subtri_bound`), and a native main
/// thread's stack is 8 MiB where Rust starts other threads with 2 MiB;
/// solidcore-tess asks its planner pool for the same. `None` when the pool
/// cannot start: the sweep then runs on the calling thread, as it did
/// serially.
fn sweep_pool() -> Option<&'static rayon::ThreadPool> {
    static POOL: std::sync::OnceLock<Option<rayon::ThreadPool>> = std::sync::OnceLock::new();
    POOL.get_or_init(|| {
        rayon::ThreadPoolBuilder::new()
            .thread_name(|i| format!("camcraft-kernel-sweep-{i}"))
            .stack_size(8 << 20)
            .build()
            .ok()
    })
    .as_ref()
}

/// The sweep's shared state: the tolerance, the probe's stop rule, the
/// probe's cross-face flag, the refinement budget and the caller's time
/// bound. All shared refs, so a face runs on any sweep-pool thread.
struct Sweep<'a> {
    tol_mm: Option<f64>,
    probe: Option<ProbeStop>,
    over: Option<&'a AtomicBool>,
    budget: &'a AtomicUsize,
    stop: &'a CancelToken,
}

impl Sweep<'_> {
    /// Reserves 3 budget units for one split. `false` when the budget is
    /// spent: the caller keeps its triangle's unrefined bound.
    fn take_budget(&self) -> bool {
        let budget = self.budget;
        let mut cur = budget.load(Ordering::Relaxed);
        loop {
            if cur < 3 {
                return false;
            }
            match budget.compare_exchange_weak(cur, cur - 3, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => return true,
                Err(c) => cur = c,
            }
        }
    }

    /// The probe's cross-face flag, read at `face`'s periodic checkpoint:
    /// `true` when a face's gate tripped the acceptance expression and
    /// faces in flight may stop early. A full sweep has no flag and never
    /// soft-stops.
    fn soft_stopped(&self) -> bool {
        self.over.is_some_and(|o| o.load(Ordering::Relaxed))
    }
}

enum FaceBoundCtx<'a> {
    Analytic {
        surf: &'a brep::Surface,
        face: u32,
    },
    Parametric {
        s: &'a EvalSurface,
        dom: &'a uv::Domain,
        starts: &'a uv::Starts,
        face: u32,
    },
}

fn eval_mid(
    ctx: &FaceBoundCtx<'_>,
    a: SamplePt,
    b: SamplePt,
    n: &mut usize,
) -> Result<SamplePt, Unmeasured> {
    let p = [0, 1, 2].map(|k| 0.5 * (a.p[k] + b.p[k]));
    *n = n.saturating_add(1);
    match ctx {
        FaceBoundCtx::Analytic { surf, face } => {
            let d = analytic_distance(surf, p).ok_or(Unmeasured::NoPoint { face: *face, uv: [0.0; 2] })?;
            Ok(SamplePt { p, q: [0.0; 2], d, exact: true })
        }
        FaceBoundCtx::Parametric { s, dom, starts, face } => {
            let hint = [0, 1].map(|k| 0.5 * (a.q[k] + b.q[k]));
            let (q, d) = project_sample(s, dom, starts, p, Some(hint))
                .ok_or(Unmeasured::NoPoint { face: *face, uv: hint })?;
            Ok(SamplePt { p, q, d, exact: true })
        }
    }
}

fn ensure_projected(ctx: &FaceBoundCtx<'_>, tri: &mut [SamplePt; 3]) -> Result<(), Unmeasured> {
    let FaceBoundCtx::Parametric { s, dom, starts, face } = ctx else {
        return Ok(());
    };
    let q0 = tri[0].q;
    for (idx, pt) in tri.iter_mut().enumerate() {
        if !pt.exact {
            let (mut pq, pd) = project_sample(s, dom, starts, pt.p, Some(pt.q))
                .ok_or(Unmeasured::NoPoint { face: *face, uv: pt.q })?;
            if idx > 0 {
                pq = [uv::unwrap(pq[0], q0[0], dom.period[0]), uv::unwrap(pq[1], q0[1], dom.period[1])];
            }
            pt.q = pq;
            pt.d = pd;
            pt.exact = true;
        }
    }
    Ok(())
}

fn tri_metrics(
    ctx: &FaceBoundCtx<'_>,
    tri: [SamplePt; 3],
) -> Result<(f64, f64, bool, f64), Unmeasured> {
    let dmax = tri[0].d.max(tri[1].d).max(tri[2].d);
    // The distance to a surface is 1-Lipschitz: no point of the triangle is
    // farther from a corner than its longest side, so `dmax + side` bounds
    // it too. It shrinks with each split where the parametric bound cannot
    // (a sliver at a pole spans the whole u range in parameters, #917).
    let side = [(0, 1), (1, 2), (2, 0)]
        .map(|(a, b)| norm(sub(tri[a].p, tri[b].p)))
        .into_iter()
        .fold(0.0_f64, f64::max);
    match ctx {
        FaceBoundCtx::Analytic { surf, face } => {
            let b = analytic_tri_bound(surf, tri.map(|v| v.p), tri.map(|v| v.d))
                .ok_or(Unmeasured::NoPoint { face: *face, uv: tri[0].q })?
                .min(dmax + side);
            Ok((b, (b - dmax).max(0.0), !analytic_is_exact(surf), dmax))
        }
        FaceBoundCtx::Parametric { s, dom, face, .. } => {
            let eps = parametric_eps(s, dom, tri.map(|v| v.q))
                .ok_or(Unmeasured::NoPoint { face: *face, uv: tri[0].q })?
                .min(side);
            Ok((dmax + eps, eps, true, dmax))
        }
    }
}

fn subtri_bound(
    ctx: &FaceBoundCtx<'_>,
    mut tri: [SamplePt; 3],
    depth: u8,
    running_gate: &mut f64,
    n: &mut usize,
    sweep: &Sweep<'_>,
) -> Result<f64, Unmeasured> {
    let (mut bound, mut eps, can_refine, mut dmax) = tri_metrics(ctx, tri)?;
    if bound > *running_gate && tri.iter().any(|v| !v.exact) {
        ensure_projected(ctx, &mut tri)?;
        (bound, eps, _, dmax) = tri_metrics(ctx, tri)?;
    }
    let cap = if sweep.tol_mm.is_some() { MAX_ADAPTIVE_DEPTH } else { MAX_REFINE_DEPTH };
    let refine = bound.is_finite()
        && depth < cap
        && sweep.budget.load(Ordering::Relaxed) >= 3
        && can_refine
        && bound > *running_gate
        && match sweep.tol_mm {
            Some(tol) => dmax <= tol && bound > tol,
            None => eps > (0.15 * (*running_gate).max(dmax)).max(1e-4),
        };
    if !refine {
        *running_gate = running_gate.max(bound);
        return Ok(bound);
    }
    if sweep.stop.is_cancelled() {
        return Err(Unmeasured::Cancelled);
    }
    // Lost the reservation race at an exhausted budget: the triangle keeps
    // its unrefined bound, as a serial sweep past the cap keeps it.
    if !sweep.take_budget() {
        *running_gate = running_gate.max(bound);
        return Ok(bound);
    }
    let (m01, m12, m20) = (eval_mid(ctx, tri[0], tri[1], n)?, eval_mid(ctx, tri[1], tri[2], n)?, eval_mid(ctx, tri[2], tri[0], n)?);
    let mut worst = 0.0_f64;
    for ch in [[tri[0], m01, m20], [tri[1], m12, m01], [tri[2], m20, m12], [m01, m12, m20]] {
        worst = worst.max(subtri_bound(ctx, ch, depth + 1, running_gate, n, sweep)?);
    }
    Ok(worst)
}

fn face(
    f: &FacePlan,
    s: &EvalSurface,
    analytic: Option<&brep::Surface>,
    sweep: &Sweep<'_>,
) -> Result<(f64, f64, f64, f64, usize, bool), Unmeasured> {
    let (dom, starts) = (uv::domain(s), uv::Starts::default());
    let mut nodes: Vec<(P3, [f64; 2], f64)> = Vec::with_capacity(f.uv.len());
    for (k, uv_raw) in f.uv.iter().enumerate() {
        let node = match (f.fixed.get(k), analytic) {
            (Some(q), Some(a)) => {
                let p = [q.x, q.y, q.z];
                let d = analytic_distance(a, p).ok_or(Unmeasured::NoPoint { face: f.face, uv: *uv_raw })?;
                (p, *uv_raw, d)
            }
            (Some(q), None) => {
                let p = [q.x, q.y, q.z];
                let (pq, pd) = project_sample(s, &dom, &starts, p, Some(*uv_raw))
                    .ok_or(Unmeasured::NoPoint { face: f.face, uv: *uv_raw })?;
                (p, pq, pd)
            }
            (None, _) => {
                let p = point(s, *uv_raw).ok_or(Unmeasured::NoPoint { face: f.face, uv: *uv_raw })?;
                let d = match analytic {
                    Some(a) => analytic_distance(a, p).ok_or(Unmeasured::NoPoint { face: f.face, uv: *uv_raw })?,
                    None => 0.0,
                };
                (p, *uv_raw, d)
            }
        };
        nodes.push(node);
    }
    let ctx = match analytic {
        Some(a) => FaceBoundCtx::Analytic { surf: a, face: f.face },
        None => FaceBoundCtx::Parametric { s, dom: &dom, starts: &starts, face: f.face },
    };
    let (mut pm, mut am, mut rm, mut n, mut running_gate) = (0.0_f64, 0.0_f64, 0.0_f64, 0usize, 0.0_f64);
    let mut stopped = false;
    let exact_analytic = analytic.is_some_and(analytic_is_exact);
    let zero_pt = SamplePt { p: [0.0; 3], q: [0.0; 2], d: 0.0, exact: true };
    for (ti, t) in f.triangles.iter().enumerate() {
        // The periodic checkpoint: the caller's time bound stays a hard
        // stop, and on a probe sweep the probe flag is a soft one - a face
        // that started before another face tripped the acceptance
        // expression stops here, within 256 triangles, so the parallel
        // probe's in-flight work is bounded by the checkpoint and not by
        // the face's whole length. A soft-stopped face's partial bounds
        // are certified (every completed sample is), and the caller judges
        // the exact expression on the partial figure (#4632).
        if ti & 0xff == 0 {
            if sweep.stop.is_cancelled() {
                return Err(Unmeasured::Cancelled);
            }
            if sweep.soft_stopped() {
                stopped = true;
                break;
            }
        }
        let get = |i: u32| Some((*nodes.get(i as usize)?, *f.uv.get(i as usize)?));
        let (Some(c0), Some(c1), Some(c2)) = (get(t[0]), get(t[1]), get(t[2])) else {
            return Err(Unmeasured::BadIndex { face: f.face });
        };
        let q0 = c0.0.1;
        let q1 = [uv::unwrap(c1.0.1[0], q0[0], dom.period[0]), uv::unwrap(c1.0.1[1], q0[1], dom.period[1])];
        let q2 = [uv::unwrap(c2.0.1[0], q0[0], dom.period[0]), uv::unwrap(c2.0.1[1], q0[1], dom.period[1])];
        // A corner at a pole takes its free parameter from the others
        // (#3034), so no hint inside the triangle crosses the surface.
        let settled = if analytic.is_none() { crate::mesh_pole::settle(s, dom.period, [q0, q1, q2]) } else { None };
        let ([q0, q1, q2], same_uv) = match settled {
            Some(q) => (q, false),
            None => ([q0, q1, q2], q0 == c0.1 && q1 == c1.1 && q2 == c2.1),
        };
        let mut grid = [[zero_pt; 5]; 5];
        for (i, row) in grid.iter_mut().enumerate().take(SAMPLE_DIVISIONS + 1) {
            for (j, cell) in row.iter_mut().enumerate().take(SAMPLE_DIVISIONS - i + 1) {
                let b = [i as f64 / 4.0, j as f64 / 4.0, (4 - i - j) as f64 / 4.0];
                let mix = |x: [f64; 3]| b[0] * x[0] + b[1] * x[1] + b[2] * x[2];
                let tp = [0, 1, 2].map(|k| mix([c0.0.0[k], c1.0.0[k], c2.0.0[k]]));
                let uv_raw = [0, 1].map(|k| mix([c0.1[k], c1.1[k], c2.1[k]]));
                let sp = point(s, uv_raw).ok_or(Unmeasured::NoPoint { face: f.face, uv: uv_raw })?;
                let d_par = norm(sub(sp, tp));
                pm = pm.max(d_par);
                *cell = match (analytic, (i, j)) {
                    (Some(a), _) => {
                        let d = analytic_distance(a, tp).ok_or(Unmeasured::NoPoint { face: f.face, uv: uv_raw })?;
                        am = am.max(d);
                        SamplePt { p: tp, q: [0.0; 2], d, exact: true }
                    }
                    (None, (4, 0)) => SamplePt { p: tp, q: q0, d: c0.0.2, exact: true },
                    (None, (0, 4)) => SamplePt { p: tp, q: q1, d: c1.0.2, exact: true },
                    (None, (0, 0)) => SamplePt { p: tp, q: q2, d: c2.0.2, exact: true },
                    (None, _) => {
                        let hint = [0, 1].map(|k| b[0] * q0[k] + b[1] * q1[k] + b[2] * q2[k]);
                        let d_hint = if same_uv { d_par } else { norm(sub(point(s, hint).ok_or(Unmeasured::NoPoint { face: f.face, uv: hint })?, tp)) };
                        SamplePt { p: tp, q: hint, d: d_hint, exact: d_hint == 0.0 }
                    }
                };
                n = n.saturating_add(1);
            }
        }
        if exact_analytic && let Some(a) = analytic {
            let cs = [grid[4][0], grid[0][4], grid[0][0]];
            let b = analytic_tri_bound(a, cs.map(|v| v.p), cs.map(|v| v.d))
                .ok_or(Unmeasured::NoPoint { face: f.face, uv: [0.0; 2] })?;
            am = am.max(b);
            running_gate = running_gate.max(b);
            if sweep.probe.is_some_and(|p| p.is_over(running_gate)) {
                stopped = true;
                break;
            }
            continue;
        }
        let mut acc = |tri| -> Result<(), Unmeasured> {
            let b = subtri_bound(&ctx, tri, 0, &mut running_gate, &mut n, sweep)?;
            if analytic.is_some() { am = am.max(b); } else { rm = rm.max(b); }
            Ok(())
        };
        for i in 0..SAMPLE_DIVISIONS {
            for j in 0..(SAMPLE_DIVISIONS - i) {
                acc([grid[i][j], grid[i + 1][j], grid[i][j + 1]])?;
                if i + j + 2 <= SAMPLE_DIVISIONS {
                    acc([grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]])?;
                }
            }
        }
        if sweep.probe.is_some_and(|p| p.is_over(running_gate)) {
            stopped = true;
            break;
        }
    }
    Ok((pm, am, rm, if analytic.is_some() { am } else { rm }, n, stopped))
}
