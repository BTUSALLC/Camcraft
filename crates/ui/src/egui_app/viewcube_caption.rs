//! The caption under the view cube: the active WCS and the view name (#5495).
//!
//! Provenance: names the camera's eye direction by the cube's own faces
//! (top / front / right ...), the plain drafting words for a view; no
//! vendor material.

use crate::state::State;
use crate::viewport::Camera;

/// An eye-direction component this large (of a unit vector) counts as
/// "seen from" that side, so an isometric eye names all three sides and a
/// near-straight view names one.
const SIDE: f64 = 0.35;

/// The view's name from the side(s) the eye looks from, vertical first:
/// "Top", "Front", "Top back right". World directions, as the cube names them.
#[must_use]
pub(crate) fn view_name(cam: &Camera) -> String {
    let (_, _, (fx, fy, fz)) = cam.view_basis();
    // The eye sits opposite the view direction.
    let e = [-fx, -fy, -fz];
    let sides = [(2, "top", "bottom"), (1, "back", "front"), (0, "right", "left")];
    let mut words: Vec<&str> = Vec::new();
    for (k, pos, neg) in sides {
        let c = e.get(k).copied().unwrap_or(0.0);
        if c >= SIDE {
            words.push(pos);
        } else if c <= -SIDE {
            words.push(neg);
        }
    }
    if words.is_empty() {
        return "Custom view".to_owned();
    }
    let joined = words.join(" ");
    let mut chars = joined.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// "G54 · Top back right": the active setup's work offset, then the view.
#[must_use]
pub(crate) fn caption(state: &State, cam: &Camera) -> String {
    let active = camcraft_app::setup::active(&state.world);
    let wcs = camcraft_app::setup::wcs_name(&state.world, active.as_deref());
    format!("{wcs} \u{b7} {}", view_name(cam))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_view_is_named_by_its_three_sides() {
        assert_eq!(view_name(&Camera::default()), "Top back right");
    }

    #[test]
    fn a_straight_view_is_named_by_one_side() {
        let c = Camera::default();
        assert_eq!(view_name(&c.toward([0.0, 0.0, 1.0])), "Top");
        assert_eq!(view_name(&c.toward([0.0, -1.0, 0.0])), "Front");
        assert_eq!(view_name(&c.toward([-1.0, 0.0, 0.0])), "Left");
        assert_eq!(view_name(&c.toward([0.0, 0.0, -1.0])), "Bottom");
    }

    #[test]
    fn the_caption_names_the_active_wcs_then_the_view() {
        let state = State::new();
        let wcs = camcraft_app::setup::wcs_name(&state.world, None);
        assert_eq!(caption(&state, &Camera::default()), format!("{wcs} \u{b7} Top back right"));
    }
}
