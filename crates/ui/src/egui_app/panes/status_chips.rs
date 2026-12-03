//! The status strip's right-hand chips (#5233): units, work offset and
//! post, each read live from the document. Provenance: our own design
//! notes (UI revD slice 13); the work-offset words G54..G59 are the
//! public RS-274 / ISO 6983 names.

use egui::{Frame, Margin, Response, RichText, Stroke, Ui};

use camcraft_app::{posting, setup};

use crate::egui_app::theme::Tokens;
use crate::state::State;

/// The three chip texts, left to right: units, work offset, post.
/// Read from the world each frame, so Apply, Undo and Open show at once.
#[must_use]
pub(crate) fn texts(state: &State) -> [(String, &'static str); 3] {
    let active = setup::active(&state.world);
    let slot = setup::wcs_slot(&state.world, active.as_deref());
    let post = posting::post_of(&state.world);
    [
        (state.units().suffix().to_owned(), "Units"),
        (offset_word(slot), "Work offset"),
        (post_text(&post), "Post"),
    ]
}

/// G54..G59 for the first six slots, "Offset n" beyond (never a guess).
fn offset_word(slot: usize) -> String {
    match slot {
        0..=5 => format!("G{}", 54 + slot),
        n => format!("Offset {}", n.saturating_add(1)),
    }
}

/// The registry name, or the bare file name of a user's own post: a
/// full path never rides the strip (#2750).
fn post_text(post: &posting::PostRef) -> String {
    if let Some(name) = posting::post_name(post) {
        return name.to_owned();
    }
    match post {
        posting::PostRef::File(path) => std::path::Path::new(path)
            .file_name()
            .map_or_else(|| "custom post".to_owned(), |n| n.to_string_lossy().into_owned()),
        _ => "custom post".to_owned(),
    }
}

fn chip(ui: &mut Ui, text: &str, what: &str, pal: &Tokens) -> Response {
    Frame::new()
        .stroke(Stroke::new(1.0, pal.text_dim.gamma_multiply(0.5)))
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(8, 1))
        .show(ui, |ui| ui.label(RichText::new(text).color(pal.text_dim).small()))
        .response
        .on_hover_text(what)
}

/// Lay the chips out in a right-to-left strip so they read units, offset,
/// post from the left.
pub(super) fn show(ui: &mut Ui, state: &State, pal: &Tokens) {
    for (text, what) in texts(state).iter().rev() {
        chip(ui, text, what, pal);
    }
}

#[cfg(test)]
mod tests {
    use super::offset_word;

    #[test]
    fn offsets_read_as_g_words_then_as_numbers() {
        assert_eq!(offset_word(0), "G54");
        assert_eq!(offset_word(5), "G59");
        assert_eq!(offset_word(6), "Offset 7");
    }
}
