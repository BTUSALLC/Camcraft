//! Provenance: our own numeric commit policy over egui's documented DragValue API.

use std::cell::Cell;

use egui::{DragValue, Response, Ui, Vec2};

/// Keep text in egui's edit buffer until Enter or focus loss. Invalid text
/// never enters the draft; the operation's existing Apply command owns storage.
pub(in crate::egui_app) fn add(ui: &mut Ui, value: DragValue<'_>, size: Option<Vec2>) -> Response {
    let parsed = Cell::new(None);
    let value = value.update_while_editing(false).custom_parser(|text| {
        // Match egui's whitespace and Unicode minus handling, and refuse
        // non-finite values before they can reach an operation draft.
        let text: String = text.chars().filter(|c| !c.is_whitespace())
            .map(|c| if c == '−' { '-' } else { c }).collect();
        let number = text.parse::<f64>().ok().filter(|n| n.is_finite());
        parsed.set(Some(number.is_some()));
        number
    });
    let response = match size {
        Some(size) => ui.add_sized(size, value),
        None => ui.add(value),
    };
    let key = response.id.with("numeric_refusal");
    if let Some(valid) = parsed.get() {
        ui.data_mut(|d| d.insert_temp(key, !valid));
    }
    if ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false) {
        ui.colored_label(ui.visuals().error_fg_color, "Enter a finite number; previous value kept.");
    }
    response
}
