//! The view under the cards (#5354, UI revD): the 3D target covers the
//! whole workspace ground, and the cards draw over it. The visible view
//! (the viewport pane's image, `State::viewport_rect`) keeps the exact
//! projection it had alone: a clip-space lens maps the visible view's
//! NDC square onto its place in the ground, so the frustum only widens
//! under the cards. The visible pixels, the picks, the orbit centre and
//! the fit stay as they were; nothing reads the hidden part.
//! Provenance: an off-axis (asymmetric) frustum made by a clip-space
//! scale and shift, textbook projection math; our own code, no HSMWorks
//! material involved.

/// A screen rect in logical points: (min corner, max corner).
pub(crate) type Span = ([f32; 2], [f32; 2]);

/// The NDC scale and shift that put the visible view's NDC square at its
/// place in the ground's NDC square: `ndc_ground = s * ndc_view + t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lens {
    pub(crate) sx: f32,
    pub(crate) sy: f32,
    pub(crate) tx: f32,
    pub(crate) ty: f32,
}

/// The size of a laid-out rect: finite corners and more than one point
/// each way, else `None`.
fn size(r: Span) -> Option<[f32; 2]> {
    let finite = r.0.iter().chain(r.1.iter()).all(|v| v.is_finite());
    let (w, h) = (r.1[0] - r.0[0], r.1[1] - r.0[1]);
    (finite && w > 1.0 && h > 1.0).then_some([w, h])
}

/// Half a point of slack for a rect that egui rounded at the edge.
const SLACK: f32 = 0.5;

/// The lens of the visible view `view` in the ground `ground`. `None`
/// when either rect is not laid out, or the view is not inside the
/// ground (a stale rect): the caller then draws as before, the target
/// being the view alone.
pub(crate) fn lens(view: Span, ground: Span) -> Option<Lens> {
    let [vw, vh] = size(view)?;
    let [gw, gh] = size(ground)?;
    let inside = view.0[0] >= ground.0[0] - SLACK
        && view.0[1] >= ground.0[1] - SLACK
        && view.1[0] <= ground.1[0] + SLACK
        && view.1[1] <= ground.1[1] + SLACK;
    if !inside {
        return None;
    }
    Some(Lens {
        sx: vw / gw,
        sy: vh / gh,
        tx: (2.0 * (view.0[0] - ground.0[0]) + vw) / gw - 1.0,
        ty: 1.0 - (2.0 * (view.0[1] - ground.0[1]) + vh) / gh,
    })
}

/// `mvp` (column-major, as `Camera::mvp` gives it) seen through `l`:
/// clip x and y get the lens, depth and w are untouched, so the depth
/// test and the pick depth stay as before.
pub(crate) fn apply(mvp: &[[f32; 4]; 4], l: Lens) -> [[f32; 4]; 4] {
    let mut m = *mvp;
    for col in &mut m {
        col[0] = l.sx * col[0] + l.tx * col[3];
        col[1] = l.sy * col[1] + l.ty * col[3];
    }
    m
}

/// Where the visible view lies in a target of `extent` pixels that covers
/// the ground: its top-left pixel and its pixel size, held inside the
/// target and never zero. `None` as for `lens`.
pub(crate) fn view_px(view: Span, ground: Span, extent: (u32, u32)) -> Option<((u32, u32), (u32, u32))> {
    lens(view, ground)?;
    let [gw, gh] = size(ground)?;
    let [vw, vh] = size(view)?;
    let axis = |off: f32, len: f32, whole: f32, px: u32| -> (u32, u32) {
        let px = px.max(1);
        let k = px as f32 / whole;
        let at = ((off * k).round().max(0.0) as u32).min(px - 1);
        let n = ((len * k).round().max(1.0) as u32).min(px - at);
        (at, n)
    };
    let (x, w) = axis(view.0[0] - ground.0[0], vw, gw, extent.0);
    let (y, h) = axis(view.0[1] - ground.0[1], vh, gh, extent.1);
    Some(((x, y), (w, h)))
}

/// The size in points the 3D target is made for: the ground's when the
/// view has a lens in it, else `view_points` (the view alone, as before).
pub(crate) fn target_points(view: Span, ground: Span, view_points: [f32; 2]) -> [f32; 2] {
    match (lens(view, ground), size(ground)) {
        (Some(_), Some(g)) => g,
        _ => view_points,
    }
}

/// How far the target's aspect may differ from the ground's before the
/// lens is dropped: the target follows the layout one frame late, and a
/// target made for the view alone (a capture tool) must not get it.
const ASPECT_SLACK: f32 = 0.02;

/// One frame's projection into a target of `extent` pixels: the mvp, and
/// the visible view's pixel size and top-left pixel in the target (the
/// traced stock is marched for the view alone).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    pub(crate) mvp: [[f32; 4]; 4],
    pub(crate) view: (u32, u32),
    pub(crate) origin: (u32, u32),
}

/// The frame for `cam`: through the lens when the target covers the
/// ground, else the plain view-alone projection of the whole target.
pub(crate) fn frame(cam: &crate::viewport::Camera, view: Span, ground: Span, extent: (u32, u32)) -> Frame {
    let (ew, eh) = (extent.0.max(1), extent.1.max(1));
    let plain = Frame { mvp: cam.mvp(f64::from(ew) / f64::from(eh)), view: (ew, eh), origin: (0, 0) };
    let (Some(l), Some([gw, gh]), Some([vw, vh])) = (lens(view, ground), size(ground), size(view)) else { return plain };
    let (target, ground_aspect) = (ew as f32 / eh as f32, gw / gh);
    if ((target - ground_aspect) / ground_aspect).abs() > ASPECT_SLACK {
        return plain;
    }
    let Some((origin, px)) = view_px(view, ground, (ew, eh)) else { return plain };
    Frame { mvp: apply(&cam.mvp(f64::from(vw / vh)), l), view: px, origin }
}

/// The texture coordinates of the visible view in the ground's target,
/// for the viewport pane's own image; the whole texture when there is no
/// lens.
pub(crate) fn uv(view: Span, ground: Span) -> egui::Rect {
    let full = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    let (Some(_), Some([gw, gh])) = (lens(view, ground), size(ground)) else { return full };
    let u = |x: f32| (x - ground.0[0]) / gw;
    let v = |y: f32| (y - ground.0[1]) / gh;
    egui::Rect::from_min_max(egui::pos2(u(view.0[0]), v(view.0[1])), egui::pos2(u(view.1[0]), v(view.1[1])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport::Camera;

    const GROUND: Span = ([0.0, 60.0], [1280.0, 700.0]);
    const VIEW: Span = ([230.0, 92.0], [990.0, 692.0]);

    fn screen(mvp: &[[f32; 4]; 4], r: Span, q: [f64; 3]) -> [f32; 2] {
        let uv = crate::interact::project_uv(mvp, q).expect("in front of the eye");
        [r.0[0] + uv[0] * (r.1[0] - r.0[0]), r.0[1] + uv[1] * (r.1[1] - r.0[1])]
    }

    /// #5354: a point of the model lands on the same screen point through
    /// the ground's target as through the view alone, so the visible view
    /// shows and picks what it showed before; points beyond the view land
    /// under the cards, on the same widened frustum.
    #[test]
    fn the_lens_keeps_the_visible_view_where_it_was() {
        let cam = Camera::frame([0.0, 0.0, 0.0], 40.0).toward([0.5, -0.6, 0.62]);
        let aspect = f64::from((VIEW.1[0] - VIEW.0[0]) / (VIEW.1[1] - VIEW.0[1]));
        let alone = cam.mvp(aspect);
        let l = lens(VIEW, GROUND).expect("the view is inside the ground");
        let wide = apply(&alone, l);
        for q in [[0.0, 0.0, 0.0], [10.0, -5.0, 3.0], [-12.0, 8.0, -4.0], [60.0, 0.0, 0.0]] {
            let a = screen(&alone, VIEW, q);
            let b = screen(&wide, GROUND, q);
            assert!((a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01, "{q:?}: {a:?} vs {b:?}");
        }
        // Depth and w are the lens's own business no more: untouched.
        for (c, w) in alone.iter().zip(wide.iter()) {
            assert_eq!((c[2], c[3]), (w[2], w[3]));
        }
    }

    /// The frame goes through the lens only for a target made for the
    /// ground; a target made for the view alone (a capture tool, the
    /// first frames) keeps the plain projection of the whole target.
    #[test]
    fn the_frame_takes_the_lens_only_for_a_ground_target() {
        let cam = Camera::frame([0.0, 0.0, 0.0], 40.0);
        let f = frame(&cam, VIEW, GROUND, (2560, 1280));
        assert_eq!((f.view, f.origin), ((1520, 1200), (460, 64)));
        assert_eq!(f.mvp, apply(&cam.mvp(f64::from(760.0_f32 / 600.0)),lens(VIEW, GROUND).expect("lens")));
        let alone = frame(&cam, VIEW, GROUND, (1520, 1200));
        assert_eq!((alone.view, alone.origin), ((1520, 1200), (0, 0)));
        assert_eq!(alone.mvp, cam.mvp(1520.0 / 1200.0));
        assert_eq!(target_points(VIEW, GROUND, [760.0, 600.0]), [1280.0, 640.0]);
        assert_eq!(target_points(([0.0; 2], [0.0; 2]), GROUND, [760.0, 600.0]), [760.0, 600.0]);
    }

    /// A view that fills the ground needs no lens: identity scale, no shift.
    #[test]
    fn a_view_that_fills_the_ground_is_its_own_lens() {
        let l = lens(GROUND, GROUND).expect("laid out");
        for (got, want) in [(l.sx, 1.0), (l.sy, 1.0), (l.tx, 0.0), (l.ty, 0.0)] {
            assert!((got - want).abs() < 1e-6, "{l:?}");
        }
        assert_eq!(uv(GROUND, GROUND), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)));
    }

    /// A rect that is not laid out, not finite, or not inside the ground
    /// gives no lens: the caller draws as before, never a NaN matrix.
    #[test]
    fn no_lens_for_a_degenerate_or_stale_rect() {
        let zero: Span = ([0.0, 0.0], [0.0, 0.0]);
        assert_eq!(lens(zero, GROUND), None);
        assert_eq!(lens(VIEW, zero), None);
        assert_eq!(lens(([f32::NAN, 0.0], [10.0, 10.0]), GROUND), None);
        assert_eq!(lens(([-50.0, 92.0], [990.0, 692.0]), GROUND), None, "outside the ground");
        assert_eq!(view_px(zero, GROUND, (100, 100)), None);
        assert_eq!(uv(zero, GROUND).max, egui::pos2(1.0, 1.0));
    }

    /// The view's pixels in the ground's target: in the target, never zero.
    #[test]
    fn the_view_pixels_sit_inside_the_target() {
        let ((x, y), (w, h)) = view_px(VIEW, GROUND, (2560, 1280)).expect("laid out");
        assert_eq!((x, y, w, h), (460, 64, 1520, 1200));
        let ((x, y), (w, h)) = view_px(VIEW, GROUND, (1, 1)).expect("laid out");
        assert!(x < 1 && y < 1 && w >= 1 && h >= 1);
        let r = uv(VIEW, GROUND);
        assert!((r.min.x - 230.0 / 1280.0).abs() < 1e-6 && (r.max.y - 632.0 / 640.0).abs() < 1e-6, "{r:?}");
    }
}
