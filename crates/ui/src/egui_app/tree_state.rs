//! The state column of a Browser row (#5498): a word and a glyph at the right
//! edge of the row, drawn whole. The name takes the cut when the row is
//! narrow. The word comes from `OperationState` (#5488) in `browser_tree`.
//! Provenance: our own layout; the glyphs are the bundled status badges.

use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Vec2};

use super::icons::{Icon, IconSet};
use super::theme::Tokens;

/// Which ink the state word wears. The word and the glyph carry the meaning,
/// so the ink is never the only cue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Quiet,
    Warn,
}

/// The state column of one row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowState {
    pub word: &'static str,
    pub glyph: Icon,
    pub tone: Tone,
    /// Hover text of the whole row (the kind, or the reason of a refusal).
    pub hover: String,
}

/// Gap between the word and its glyph, and glyph edge as a share of the row glyph.
const GAP: f32 = 4.0;
const GLYPH_SHARE: f32 = 0.75;

impl RowState {
    fn ink(&self, pal: &Tokens) -> Color32 {
        match self.tone {
            Tone::Quiet => pal.text_dim,
            Tone::Warn => pal.warn_ink,
        }
    }

    /// Width of the column: word, gap, glyph. Never zero for a real state.
    pub(super) fn width(&self, painter: &Painter, pal: &Tokens, font: f32, glyph_px: f32) -> f32 {
        let word = painter.layout_no_wrap(self.word.to_owned(), FontId::proportional(font), self.ink(pal));
        word.size().x + GAP + glyph_px * GLYPH_SHARE
    }

    /// Paint the column with its right edge at `right`, centred on `y`.
    pub(super) fn paint(&self, painter: &Painter, pal: &Tokens, icons: Option<&IconSet>, at: Pos2, font: f32, glyph_px: f32) {
        // `at`: the right edge and the vertical centre of the column.
        let (right, y) = (at.x, at.y);
        let ink = self.ink(pal);
        let g = glyph_px * GLYPH_SHARE;
        if let Some(tex) = icons.and_then(|s| s.texture(self.glyph)) {
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.image(tex.id(), Rect::from_center_size(Pos2::new(right - g * 0.5, y), Vec2::splat(g)), uv, ink);
        }
        painter.text(Pos2::new(right - g - GAP, y), Align2::RIGHT_CENTER, self.word, FontId::proportional(font), ink);
    }
}
