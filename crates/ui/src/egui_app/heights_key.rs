//! The heights key card (#5231, revD slice 5): a small card at the view's
//! top-left that lists each height plane of the open operation - a sample
//! of its line in the plane's colour, its name and its value - so the
//! levels read like a map key and not only as tags in the scene.
//!
//! Provenance: our own viewport legend (a key for coloured levels, as on a
//! drawing or a map), written for the revD mockups of this project; no
//! vendor material consulted.
//!
//! View state only: it reads `interact::height_planes` (the draft heights
//! that the scene draws) and writes nothing. The in-scene corner tags stay:
//! they say where each plane is, the card says what each colour means.

use crate::interact;
use crate::state::State;

/// The accessible name of the card.
pub(crate) const KEY_LABEL: &str = "Heights key";
/// The card's title; the open operation's name follows it.
pub(crate) const KEY_TITLE: &str = "Heights";
/// The card's inset from the view's left edge.
const INSET: f32 = 10.0;
/// Room kept above the card for one folded-pane pill of revD slice 4
/// (#5230: inset 8, height 24, gap 6), so the two never share pixels.
pub(crate) const PILL_ROOM: f32 = 8.0 + 24.0 + 6.0;
const PAD: f32 = 8.0;
/// The line sample's length and its gap to the row's text.
const SWATCH: f32 = 18.0;
const SWATCH_GAP: f32 = 6.0;
const ROW_GAP: f32 = 3.0;
/// The clear space to the view cube and the pill.
const GAP: f32 = 8.0;

/// One row of the key: the plane's line colour and its text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub rgb: [f32; 3],
    pub text: String,
}

/// The key's rows, top to bottom in the order the planes are listed: no
/// open operation (or a hidden one) gives no rows, and no card.
#[must_use]
pub(crate) fn rows(state: &State) -> Vec<Row> {
    interact::height_planes(state)
        .iter()
        .map(|p| Row {
            rgb: p.rgb,
            text: format!("{} {}", p.name, crate::height_display::value(state, p.z)),
        })
        .collect()
}

/// The card's rect for a measured title and measured rows: at the view's
/// top-left under the pill room. None when it would leave the pane, meet
/// the view cube or reach down to the Display pill.
#[must_use]
pub(crate) fn card_rect(
    pane: egui::Rect,
    title: egui::Vec2,
    rows: &[egui::Vec2],
    cube: Option<egui::Rect>,
    pill: egui::Rect,
) -> Option<egui::Rect> {
    let row_w = rows.iter().map(|r| r.x).fold(0.0_f32, f32::max);
    let rows_h: f32 = rows.iter().map(|r| r.y + ROW_GAP).sum();
    let w = 2.0 * PAD + title.x.max(SWATCH + SWATCH_GAP + row_w);
    let h = 2.0 * PAD + title.y + rows_h;
    let r = egui::Rect::from_min_size(egui::pos2(pane.min.x + INSET, pane.min.y + PILL_ROOM), egui::vec2(w, h));
    let clear = |o: egui::Rect| !r.expand(GAP).intersects(o);
    let inside = r.max.x <= pane.max.x && r.max.y <= pane.max.y;
    (inside && cube.is_none_or(clear) && clear(pill)).then_some(r)
}

fn rgb8(rgb: [f32; 3]) -> egui::Color32 {
    let c = |v: f32| (v * 255.0).clamp(0.0, 255.0) as u8;
    egui::Color32::from_rgb(c(rgb[0]), c(rgb[1]), c(rgb[2]))
}

/// Paint the card over the view `pane` and return its rect, or None when
/// no operation is open or the pane has no room for it.
pub(crate) fn paint(
    ui: &egui::Ui,
    pane: egui::Rect,
    state: &State,
    cube: Option<egui::Rect>,
    pill: egui::Rect,
    font: &egui::FontId,
) -> Option<egui::Rect> {
    let rows = rows(state);
    if rows.is_empty() {
        return None;
    }
    let pal = super::theme::current();
    let lay = |t: String| ui.ctx().fonts_mut(|f| f.layout_no_wrap(t, font.clone(), pal.overlay_text));
    let title = lay(format!("{KEY_TITLE} · {}", state.op_ui.name));
    let texts: Vec<_> = rows.iter().map(|r| lay(r.text.clone())).collect();
    let sizes: Vec<_> = texts.iter().map(|g| g.size()).collect();
    let card = card_rect(pane, title.size(), &sizes, cube, pill)?;
    let painter = ui.painter_at(pane);
    let radius = f32::from(pal.radius_window);
    painter.rect_filled(card, radius, pal.overlay_panel);
    painter.rect_stroke(card, radius, egui::Stroke::new(1.0, pal.overlay_edge), egui::StrokeKind::Inside);
    let mut y = card.min.y + PAD;
    let x = card.min.x + PAD;
    let title_h = title.size().y;
    painter.galley(egui::pos2(x, y), title, pal.overlay_text);
    y += title_h + ROW_GAP;
    for (row, g) in rows.iter().zip(texts) {
        let mid = y + g.size().y * 0.5;
        painter.line_segment(
            [egui::pos2(x, mid), egui::pos2(x + SWATCH, mid)],
            egui::Stroke::new(2.0, rgb8(row.rgb)),
        );
        let h = g.size().y;
        painter.galley(egui::pos2(x + SWATCH + SWATCH_GAP, y), g, pal.overlay_text);
        y += h + ROW_GAP;
    }
    // Hover only: the viewport under the card keeps its pointer.
    let resp = ui.interact(card, ui.scope_id().with("viewport_heights_key"), egui::Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, KEY_LABEL));
    Some(card)
}

#[cfg(test)]
#[path = "heights_key_tests.rs"]
mod tests;
