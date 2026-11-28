//! Guided creation over CamCraft's own tool editor and library controls (#4567).

use camcraft_app::commands::HolderPick;
use camcraft_app::{holder_library, model, tool_cutter, tools};
use egui::{Id, Modal, ScrollArea, Ui};

use crate::state::guided_tool::{GuidedTool, Review, Start, Step};
use crate::state::{CommandKind, State, ToolUi, is_spun_kind};

use super::fields::combo_owned;
use super::layout::{self, CTRL_W, group_open, guide, note, prop_row, text_row};
use super::tool_library_dialog::assembly_group::{clamp_check, short};
use super::{tool_preview, tool_settings_grid as rows};

pub(super) fn window(ctx: &egui::Context, state: &mut State) {
    let Some(mut draft) = state.guided_tool.take() else {
        return;
    };
    let _span = crate::frame_cost::span("ui/guided_tool");
    let step = draft.step;
    let index = match step {
        Step::Start => 0,
        Step::Cutter => 1,
        Step::Holder => 2,
        Step::Review => 3,
    };
    let width = (ctx.viewport_rect().width() - 32.0).clamp(220.0, 680.0);
    let height = (ctx.viewport_rect().height() - 176.0).max(100.0);
    let response = Modal::new(Id::new("guided-new-tool")).show(ctx, |ui| {
        ui.set_width(width);
        layout::list_row(ui, egui::RichText::new("Guided setup: New tool").strong());
        let name = match step {
            Step::Start => "Starting point",
            Step::Cutter => "Cutter geometry",
            Step::Holder => "Holder and stick-out",
            Step::Review => "Review and add",
        };
        guide::heading(ui, index + 1, Step::ALL.len(), name, draft.focus_step);
        draft.focus_step = false;
        let blocked = ScrollArea::vertical()
            .id_salt(name)
            .max_height(height)
            .show(ui, |ui| match step {
                Step::Start => start(ui, state, &mut draft),
                Step::Cutter => {
                    cutter(ui, state, &mut draft);
                    None
                }
                Step::Holder => {
                    holder(ui, state, &mut draft);
                    None
                }
                Step::Review => review(ui, state, &mut draft),
            })
            .inner;
        if let Some(error) = &draft.finish_error {
            super::error_text::error_text(ui, ui.visuals().error_fg_color, error);
        }
        guide::navigation(ui, index == 0, step == Step::Review, blocked.as_deref())
    });
    if response.should_close() || matches!(response.inner, Some(guide::Direction::Cancel)) {
        return;
    }
    match response.inner {
        Some(guide::Direction::Next) => {
            if let Some(&next) = Step::ALL.get(index + 1) {
                draft.go_to(next);
            }
        }
        Some(guide::Direction::Back) => {
            if let Some(&back) = index.checked_sub(1).and_then(|i| Step::ALL.get(i)) {
                draft.go_to(back);
            }
        }
        Some(guide::Direction::Finish) => state.pending.push_back(CommandKind::FinishGuidedTool),
        _ => {}
    }
    if draft.focus_step {
        ctx.request_repaint();
    }
    state.guided_tool = Some(draft);
}

fn start(ui: &mut Ui, state: &State, draft: &mut GuidedTool) -> Option<String> {
    let before = draft.start;
    layout::radio_value(
        ui,
        &mut draft.start,
        Start::Empty,
        "Start with an empty draft",
    );
    layout::radio_value(
        ui,
        &mut draft.start,
        Start::Catalog,
        "Start from a catalog tool",
    );
    layout::radio_value(
        ui,
        &mut draft.start,
        Start::Document,
        "Copy a document tool",
    );
    if draft.start != before {
        draft.set_source(None, state.new_tool_draft());
    }
    let (label, tools): (_, Vec<(String, tools::Tool)>) = match draft.start {
        Start::Empty => {
            note(
                ui,
                "Start with the same defaults as the regular New tool editor.",
            );
            return None;
        }
        Start::Catalog => {
            note(
                ui,
                "The catalog is read-only. Changes apply to the new document tool.",
            );
            (
                "Catalog tool",
                tools::catalog()
                    .into_iter()
                    .map(|(n, t)| (n.to_owned(), t))
                    .collect(),
            )
        }
        Start::Document => {
            note(
                ui,
                "Copy the cutter definition and cutting data. Choose a new holder; bodies and component links are not copied.",
            );
            let tools = state
                .tool_names()
                .into_iter()
                .filter_map(|name| {
                    let entity = model::find_by_name(&state.world, &name)?;
                    Some((name, model::tool_of(&state.world, &entity)?))
                })
                .collect();
            ("Document tool", tools)
        }
    };
    let tools: Vec<_> = tools
        .into_iter()
        .filter(|(_, t)| crate::machine_modes::tool_kind_offered(&state.world, t.kind))
        .collect();
    let mut names = vec![format!("Choose a {}", label.to_lowercase())];
    names.extend(tools.iter().map(|(name, _)| name.clone()));
    let before = draft
        .source
        .as_ref()
        .and_then(|name| names.iter().skip(1).position(|n| n == name))
        .map_or(0, |i| i + 1);
    let mut selected = before;
    prop_row(ui, label, |ui| {
        combo_owned(ui, "source_tool", &mut selected, &names)
    });
    if selected != before {
        if let Some((name, tool)) = selected.checked_sub(1).and_then(|i| tools.get(i)) {
            let new_name = state.new_tool_draft().name;
            draft.set_source(
                Some(name.clone()),
                ToolUi::from_tool(&new_name, tool, false),
            );
        } else {
            draft.set_source(None, state.new_tool_draft());
        }
    }
    if let Some(source) = &draft.source {
        if draft.start == Start::Document
            && model::find_by_name(&state.world, source)
                .and_then(|entity| tool_cutter::cutter_of(&state.world, &entity))
                .is_some()
        {
            return Some(
                "This tool has a drawn cutter. Use Duplicate in the tool library to keep its outline.".into(),
            );
        }
        None
    } else if tools.is_empty() {
        Some(format!(
            "No compatible {} is available.",
            label.to_lowercase()
        ))
    } else {
        Some(format!("Choose a {} first.", label.to_lowercase()))
    }
}

fn cutter(ui: &mut Ui, state: &mut State, guide: &mut GuidedTool) {
    std::mem::swap(&mut state.tool_ui, &mut guide.draft);
    let fields = |ui: &mut Ui, state: &mut State| {
        text_row(
            ui,
            "Name",
            &mut state.tool_ui.name,
            "guided_tool_name",
            CTRL_W * 1.3,
        );
        rows::type_row(ui, state);
        rows::diameter_row(ui, state);
        rows::corner_row(ui, state);
        rows::flute_row(ui, state);
        group_open(ui, "Advanced cutter geometry", None, false, |ui| {
            rows::kind_specific(ui, state);
            rows::shank_rows(ui, state);
            rows::centre_cutting_row(ui, state);
        });
    };
    let drawing = |ui: &mut Ui, state: &State| {
        tool_preview::draw(
            ui,
            &state.tool_ui.to_tool(),
            state.units(),
            None,
            None,
            false,
        );
    };
    if ui.available_width() >= 540.0 {
        ui.columns(2, |columns| {
            fields(&mut columns[0], state);
            drawing(&mut columns[1], state);
        });
    } else {
        fields(ui, state);
        drawing(ui, state);
    }
    std::mem::swap(&mut state.tool_ui, &mut guide.draft);
}

fn holder(ui: &mut Ui, state: &State, guide: &mut GuidedTool) {
    let mut picks = vec![HolderPick::MachineDefault, HolderPick::Bare];
    let mut names = vec!["Machine default".into(), "No library holder".into()];
    if is_spun_kind(guide.draft.tool_kind()) {
        for row in holder_library::picker_rows() {
            let name = row.name();
            picks.push(HolderPick::Named(name.clone()));
            names.push(name);
        }
    }
    let mut selected = picks
        .iter()
        .position(|pick| *pick == guide.holder)
        .unwrap_or(0);
    prop_row(ui, "Holder", |ui| {
        combo_owned(ui, "guided_holder", &mut selected, &names)
    });
    if let Some(pick) = picks.get(selected) {
        guide.holder = pick.clone();
    }
    group_open(ui, "Stand-in holder cylinder", None, false, |ui| {
        rows::holder_cylinder(ui, state.units(), &mut guide.draft);
    });

    let shank = guide.draft.shank_d;
    match guide.review(state) {
        Ok(review) => assembly(ui, state, review, shank),
        Err(error) => {
            note(ui, error);
        }
    }
}

fn review(ui: &mut Ui, state: &mut State, guide: &mut GuidedTool) -> Option<String> {
    let filename = state
        .project_path
        .as_deref()
        .and_then(|path| path.file_name());
    let document = filename
        .map(|name| name.to_string_lossy())
        .unwrap_or("Untitled".into());
    value(
        ui,
        "Destination",
        format!("Document tool library ({document})"),
    );
    let units = state.units();
    value(ui, "Tool name", guide.draft.name.trim());
    value(ui, "Cutter type", rows::kind_name(guide.draft.kind));
    value(
        ui,
        "Cutter size",
        format!("{} {}", short(guide.draft.diameter, units), units.suffix()),
    );

    std::mem::swap(&mut state.tool_ui, &mut guide.draft);
    group_open(ui, "Cutting data (optional)", None, false, |ui| {
        note(
            ui,
            "Open to edit speeds, feeds or material rows. Leave closed to keep the draft values.",
        );
        rows::cutting(ui, state);
    });
    std::mem::swap(&mut state.tool_ui, &mut guide.draft);
    let shank = guide.draft.shank_d;
    match guide.review(state) {
        Ok(review) => {
            value(ui, "Tool number", format!("T{}", review.number));
            assembly(ui, state, review, shank);
            if let Some(warning) = &review.warning {
                note(ui, warning);
            }
            None
        }
        Err(error) => Some(error.to_owned()),
    }
}

fn assembly(ui: &mut Ui, state: &State, review: &Review, shank: f64) {
    let units = state.units();
    if let Some(holder) = &review.holder {
        let length = |v| format!("{} {}", short(v, units), units.suffix());
        value(ui, "Holder to add", &holder.entry);
        value(ui, "Stick-out", length(holder.projection));
        value(ui, "Holder gauge length", length(holder.gauge_len));
        value(
            ui,
            "Gauge length",
            length(holder.gauge_len + holder.projection),
        );
        let resolved = holder.resolve();
        let check = clamp_check(
            &holder.entry,
            resolved.as_ref().map_err(ToString::to_string),
            shank,
            units,
        );
        match check {
            Ok(text) | Err(text) => note(ui, text),
        };
    } else {
        value(ui, "Holder to add", "No library holder");
        note(
            ui,
            "No library gauge length or clamping result applies. The stand-in cylinder is used if specified.",
        );
    }
    if let Some(text) = &review.note {
        note(ui, text);
    }
}

fn value(ui: &mut Ui, label: &str, text: impl Into<egui::WidgetText>) {
    prop_row(ui, label, |ui| layout::list_row(ui, text));
}
