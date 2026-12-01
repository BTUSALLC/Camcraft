//! The Model page's "Align to Z plane" section (#4565): pick one flat
//! face of the model on the page, choose which way the face looks (down
//! is the default: the part stands above the plane), keep or drop the
//! placement at Z = 0, see the solved pose here and in the viewport, then
//! Apply or Cancel. The draft is view state (`crate::model_align_pick`);
//! Apply queues `CommandKind::AlignModelToZ`, the undoable
//! `AlignModelToZPlane`. Only this model moves; the setup's part
//! alignment is read, never written. Short lines, so every control stays
//! on screen in a narrow Properties pane.
//!
//! Provenance: our own UI over plain datum-face practice; no vendor
//! material consulted.

use egui::{RichText, Ui};

use camcraft_app::geometry::quat_to_euler;
use camcraft_app::pick::FaceDir;
use camcraft_app::units;

use crate::model_align_pick;
use crate::pick_words;
use crate::state::{CommandKind, State};

/// The read-only target line.
pub(crate) const TARGET: &str = "Active setup XY plane \u{b7} Z = 0";

/// The section for the model `name` on the Model page.
pub(super) fn section(ui: &mut Ui, state: &mut State, name: &str) {
    // A draft of another model retires when the page moves to this one.
    if state.model_align.as_ref().is_some_and(|d| d.model != name) {
        state.model_align = None;
    }
    ui.add_space(6.0);
    ui.label("Align to Z plane");
    ui.label(RichText::new(TARGET).weak());
    let armed = model_align_pick::collecting(state);
    let pick_text = if armed { "Stop picking" } else { "Pick a face" };
    if super::pick_button::pick_button(ui, armed, pick_text)
        .on_hover_text("Click one flat face of this model in the viewport. Only this model moves.")
        .clicked()
    {
        if armed {
            model_align_pick::stop(state);
        } else {
            model_align_pick::arm(state, name);
        }
    }
    let Some((mut dir, mut place, picks, refusal)) =
        state.model_align.as_ref().map(|d| (d.dir, d.place, d.picks.clone(), d.refusal.clone()))
    else {
        return;
    };
    let picked = match picks.first() {
        Some(g) => format!("{} ({})", camcraft_app::pick::geo_label(&state.world, g), pick_words::selected(&picks)),
        None => "nothing picked yet".to_owned(),
    };
    ui.label(RichText::new(format!("Picked: {}", pick_words::plain(&picked))).weak());
    if let Some(why) = &refusal {
        ui.label(RichText::new(format!("Not taken: {why}")).weak());
    }
    ui.label("Face direction");
    ui.horizontal(|ui| {
        ui.radio_value(&mut dir, FaceDir::Down, "Down")
            .on_hover_text("The picked face looks along -Z: the part stands above the plane.");
        ui.radio_value(&mut dir, FaceDir::Up, "Up").on_hover_text("The picked face looks along +Z.");
    });
    ui.checkbox(&mut place, "Place face at Z = 0")
        .on_hover_text("On: the picked face is set on the setup Z = 0 plane. Off: only the orientation changes.");
    if let Some(d) = state.model_align.as_mut() {
        d.dir = dir;
        d.place = place;
    }
    // The command's own solve: a refusal greys Apply out with the reason.
    let solved = model_align_pick::solved(state);
    let u = state.units();
    let why = match &solved {
        Some(Ok(s)) => {
            let (r, p, y) = quat_to_euler(s.pose.rot);
            ui.label(format!(
                "Lands at X {}, Y {}, Z {} {}",
                units::len(s.pose.pos.x, u, 3),
                units::len(s.pose.pos.y, u, 3),
                units::len(s.pose.pos.z, u, 3),
                u.suffix()
            ));
            ui.label(format!(
                "Rotation: roll {:.3}\u{b0}, pitch {:.3}\u{b0}, yaw {:.3}\u{b0}",
                r.to_degrees(),
                p.to_degrees(),
                y.to_degrees()
            ));
            None
        }
        Some(Err(why)) => Some(why.clone()),
        None => Some("no face is picked".to_owned()),
    };
    if let Some(why) = &why {
        ui.label(RichText::new(format!("Cannot apply: {why}")).weak());
    }
    ui.horizontal(|ui| {
        let tip = why.clone().unwrap_or_else(|| "Move this model to the previewed pose (one undo step).".to_owned());
        if ui
            .add_enabled(why.is_none(), egui::Button::new("Apply alignment"))
            .on_hover_text(&tip)
            .on_disabled_hover_text(&tip)
            .clicked()
            && let Some(d) = state.model_align.as_ref()
        {
            state.pending.push_back(CommandKind::AlignModelToZ { model: d.model.clone(), picks: d.picks.clone(), lay: d.lay() });
        }
        if ui.button("Cancel").on_hover_text("Drop the pick and the preview. The model does not move.").clicked() {
            model_align_pick::cancel(state);
        }
    });
    ui.label(
        RichText::new(
            "Stock made from this model, or the stock of a one-model document, moves with it. Shared stock stays. \
             Paths that read this model must be generated again.",
        )
        .weak(),
    );
}
