//! The heights key card's placement (#5231): top-left under the room of a
//! folded-pane pill, clear of the view cube and the Display pill, and
//! dropped when the pane has no room. No open operation, no rows.
//! Provenance: our own tests over our own layout; no vendor material.
//! Gate map: covers ui::egui_app::heights_key.

use super::*;
use crate::egui_app::{viewcube, viewport_bar};

fn pane(w: f32, h: f32) -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, h))
}

#[test]
fn the_card_sits_top_left_and_clears_the_cube_and_the_pill() {
    for (w, h) in [(1366.0_f32, 768.0_f32), (900.0, 600.0), (viewcube::min_width(), 260.0)] {
        let p = pane(w, h);
        let cube = viewcube::Hud::new(p).map(|hud| hud.cube);
        let pill = viewport_bar::bar_rect(p);
        let rows = [egui::vec2(90.0, 13.0); 3];
        let card = card_rect(p, egui::vec2(110.0, 13.0), &rows, cube, pill);
        let Some(card) = card else {
            assert!(h < 300.0, "a {w} x {h} pane has room for three rows");
            continue;
        };
        assert_eq!(card.min, egui::pos2(INSET, PILL_ROOM), "top-left, under the pill room");
        assert!(cube.is_none_or(|c| !card.intersects(c)), "the card {card:?} meets the cube");
        assert!(!card.intersects(pill), "the card {card:?} meets the Display pill");
        assert!(p.contains(card.max), "the card stays in the pane");
    }
}

#[test]
fn the_card_is_dropped_when_it_would_reach_the_pill() {
    let p = pane(600.0, 200.0);
    let pill = viewport_bar::bar_rect(p);
    let rows = [egui::vec2(90.0, 13.0); 8];
    assert_eq!(card_rect(p, egui::vec2(110.0, 13.0), &rows, None, pill), None);
}

#[test]
fn no_open_operation_gives_no_rows() {
    let state = State::new();
    assert!(rows(&state).is_empty(), "no operation open: no key");
}
