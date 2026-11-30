//! Where a ball touches a model, for the tests (#4983): the model
//! point nearest a ball centre, by a plain search of all the facets.
//! It is the test's own reading; it shares no code with the reading
//! the generator uses (`multiaxis::rotary::contact`).
//!
//! Provenance: our own test helper; the closest point of a triangle
//! (projection onto the plane, else the nearest edge point) is
//! textbook geometry.

use camcraft_app::geometry::{Point3, Triangle};

type V = [f64; 3];

fn v(p: Point3) -> V {
    [p.x, p.y, p.z]
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn along(a: V, d: V, t: f64) -> V {
    [a[0] + d[0] * t, a[1] + d[1] * t, a[2] + d[2] * t]
}

/// The point of the segment `a..b` nearest `p`.
fn on_segment(p: V, a: V, b: V) -> V {
    let d = sub(b, a);
    let len2 = dot(d, d);
    let t = if len2 > 0.0 { (dot(sub(p, a), d) / len2).clamp(0.0, 1.0) } else { 0.0 };
    along(a, d, t)
}

/// The point of the facet `t` nearest `p`: the foot of the facet's
/// normal where it stands inside the facet, else the nearest point of
/// the three edges.
fn on_facet(p: V, t: &Triangle) -> V {
    let (a, b, c) = (v(t.a), v(t.b), v(t.c));
    let n = cross(sub(b, a), sub(c, a));
    let n2 = dot(n, n);
    if n2 > 0.0 {
        let foot = along(p, n, -dot(sub(p, a), n) / n2);
        let inside = [(a, b), (b, c), (c, a)].iter().all(|(u, w)| dot(cross(sub(*w, *u), sub(foot, *u)), n) >= 0.0);
        if inside {
            return foot;
        }
    }
    let mut best = on_segment(p, a, b);
    for q in [on_segment(p, b, c), on_segment(p, c, a)] {
        if dot(sub(q, p), sub(q, p)) < dot(sub(best, p), sub(best, p)) {
            best = q;
        }
    }
    best
}

/// The model point nearest `centre` and its distance: where a ball
/// about `centre` that touches the model touches it. Of the points
/// equally near (to 1e-9 mm, a shared edge or two facets), the lowest:
/// the reading a Bottom bound must hold. None for an empty model.
pub fn nearest(facets: &[Triangle], centre: Point3) -> Option<(Point3, f64)> {
    let p = v(centre);
    let mut best: Option<(V, f64)> = None;
    for t in facets {
        let q = on_facet(p, t);
        let d = dot(sub(q, p), sub(q, p)).sqrt();
        if !d.is_finite() {
            continue;
        }
        let better = match best {
            None => true,
            Some((b, bd)) => d < bd - 1e-9 || (d <= bd + 1e-9 && q[2] < b[2]),
        };
        if better {
            best = Some((q, best.map_or(d, |(_, bd)| bd.min(d))));
        }
    }
    best.map(|(q, d)| (Point3::new(q[0], q[1], q[2]), d))
}

/// The Bottom bound on one ball of radius `r` about `centre`: the ball
/// touches the model (stands at most `tol` off it) at the nearest model
/// point, and that point is at or over `bottom - tol` in z. Ok(true) for
/// a touch over the bound, Ok(false) for a ball that touches nothing (it
/// has no touch to bound), Err naming the touch for one under the bound
/// or for an empty model.
pub fn touches_over(facets: &[Triangle], centre: Point3, r: f64, tol: f64, bottom: f64) -> Result<bool, String> {
    let (q, d) = nearest(facets, centre).ok_or("the model has no facets")?;
    if d > r + tol {
        return Ok(false);
    }
    if q.z < bottom - tol - 1e-6 {
        return Err(format!("the ball touches the model under the Bottom, at z {} ({d} from the ball center)", q.z));
    }
    Ok(true)
}
