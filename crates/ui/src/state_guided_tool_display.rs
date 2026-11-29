//! Display-only memoization for the New tool guide, over CamCraft's library and draft records.

use std::rc::Rc;

use camcraft_app::commands::HolderPick;
use camcraft_app::holder_library::{Clamp, HolderRef};
use camcraft_app::units::Unit;
use camcraft_app::{holder_library, model, tools};

use super::{SourceSnapshot, Start, State, ToolUi};
use crate::egui_app::tool_preview::CutterPreview;
use crate::egui_app::{clamp_result, clamp_text};

#[derive(Default)]
pub(crate) struct GuideDisplay {
    // Source options depend on the selected collection and the tool and
    // machine commands that advance the document revision.
    sources: Option<((Start, u64), Rc<SourceChoices>)>,
    kinds: Option<((u64, u64), Rc<KindChoices>)>,
    holders: Option<(bool, HolderChoices)>,
    clamp: Option<HolderClamp>,
    cutter: Option<(ToolUi, CutterPreview)>,
    // The snapshot is replaced only by set_source, which clears this memo.
    refusal: Option<(u64, String, Option<&'static str>)>,
    #[cfg(test)]
    pub(crate) builds: DisplayBuilds,
}

pub(crate) struct SourceChoices {
    pub(crate) names: Vec<String>,
    pub(crate) tools: Vec<(String, tools::Tool)>,
}

pub(crate) struct KindChoices {
    pub(crate) indices: Vec<usize>,
    pub(crate) labels: Vec<&'static str>,
}

pub(crate) struct HolderChoices {
    pub(crate) picks: Vec<HolderPick>,
    pub(crate) names: Vec<String>,
}

struct HolderClamp {
    entry: String,
    shank_bits: u64,
    result: Result<Clamp, String>,
    text: Option<(Unit, String)>,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DisplayBuilds {
    pub(crate) sources: usize,
    pub(crate) kinds: usize,
    pub(crate) holders: usize,
    pub(crate) clamp: usize,
    pub(crate) cutter: usize,
    pub(crate) refusal: usize,
}

impl GuideDisplay {
    pub(crate) fn sources(
        &mut self,
        state: &State,
        start: Start,
        label: &str,
    ) -> Rc<SourceChoices> {
        let key = (start, state.doc_version);
        if self.sources.as_ref().is_some_and(|(old, _)| *old != key) {
            self.sources = None;
        }
        let (_, choices) = self.sources.get_or_insert_with(|| {
            let _span = crate::frame_cost::span("ui/guided_tool/source_choices");
            #[cfg(test)]
            {
                self.builds.sources += 1;
            }
            let tools: Vec<(String, tools::Tool)> = match start {
                Start::Empty => Vec::new(),
                Start::Catalog => tools::catalog()
                    .into_iter()
                    .map(|(name, t)| (name.to_owned(), t))
                    .collect(),
                Start::Document => model::named_entities(&state.world)
                    .into_iter()
                    .filter_map(|(name, entity)| {
                        Some((name, model::tool_of(&state.world, &entity)?))
                    })
                    .collect(),
            };
            let tools: Vec<_> = tools
                .into_iter()
                .filter(|(_, tool)| {
                    crate::machine_modes::tool_kind_offered(&state.world, tool.kind)
                })
                .collect();
            let mut names = vec![format!("Choose a {}", label.to_lowercase())];
            names.extend(tools.iter().map(|(name, _)| name.clone()));
            (key, Rc::new(SourceChoices { names, tools }))
        });
        choices.clone()
    }

    pub(crate) fn kinds(
        &mut self,
        state: &State,
        build: impl FnOnce() -> KindChoices,
    ) -> Rc<KindChoices> {
        let key = (state.history.identity(), state.doc_version);
        if self.kinds.as_ref().is_some_and(|(old, _)| *old != key) {
            self.kinds = None;
        }
        let (_, choices) = self.kinds.get_or_insert_with(|| {
            let _span = crate::frame_cost::span("ui/guided_tool/kind_choices");
            #[cfg(test)]
            {
                self.builds.kinds += 1;
            }
            (key, Rc::new(build()))
        });
        choices.clone()
    }

    pub(crate) fn holders(&mut self, spun: bool) -> &HolderChoices {
        if self.holders.as_ref().is_some_and(|(old, _)| *old != spun) {
            self.holders = None;
        }
        let (_, choices) = self.holders.get_or_insert_with(|| {
            let _span = crate::frame_cost::span("ui/guided_tool/holder_choices");
            #[cfg(test)]
            {
                self.builds.holders += 1;
            }
            let mut picks = vec![HolderPick::MachineDefault, HolderPick::Bare];
            let mut names = vec!["Machine default".into(), "No library holder".into()];
            if spun {
                for row in holder_library::picker_rows() {
                    let name = row.name();
                    picks.push(HolderPick::Named(name.clone()));
                    names.push(name);
                }
            }
            (spun, HolderChoices { picks, names })
        });
        choices
    }

    pub(super) fn holder_clamp(&mut self, holder: &HolderRef, shank: f64, units: Unit) -> &str {
        // HolderRef resolves against compiled-in tables. The canonical name
        // identifies the entry's contents for the life of this guide.
        let shank_bits = shank.to_bits();
        if self
            .clamp
            .as_ref()
            .is_some_and(|old| old.entry != holder.entry || old.shank_bits != shank_bits)
        {
            self.clamp = None;
        }
        let check = self.clamp.get_or_insert_with(|| {
            let _span = crate::frame_cost::span("ui/guided_tool/holder_clamp");
            #[cfg(test)]
            {
                self.builds.clamp += 1;
            }
            let resolved = holder.resolve();
            HolderClamp {
                entry: holder.entry.clone(),
                shank_bits,
                result: clamp_result(
                    &holder.entry,
                    resolved.as_ref().map_err(ToString::to_string),
                    shank,
                ),
                text: None,
            }
        });
        match &check.result {
            Ok(clamp) => {
                if check.text.as_ref().is_some_and(|(old, _)| *old != units) {
                    check.text = None;
                }
                &check
                    .text
                    .get_or_insert_with(|| (units, clamp_text(*clamp, shank, units)))
                    .1
            }
            Err(error) => error,
        }
    }

    pub(crate) fn cutter(&mut self, draft: &ToolUi) -> &CutterPreview {
        if self.cutter.as_ref().is_some_and(|(old, _)| old != draft) {
            self.cutter = None;
        }
        let (_, preview) = self.cutter.get_or_insert_with(|| {
            let _span = crate::frame_cost::span("ui/guided_tool/cutter_preview");
            #[cfg(test)]
            {
                self.builds.cutter += 1;
            }
            (draft.clone(), CutterPreview::new(draft.to_tool()))
        });
        preview
    }

    pub(super) fn clear_source_refusal(&mut self) {
        self.refusal = None;
    }

    pub(super) fn source_refusal(
        &mut self,
        state: &State,
        source: &SourceSnapshot,
    ) -> Option<&'static str> {
        if self
            .refusal
            .as_ref()
            .is_some_and(|(rev, name, _)| *rev != state.doc_version || *name != source.name)
        {
            self.refusal = None;
        }
        self.refusal
            .get_or_insert_with(|| {
                let _span = crate::frame_cost::span("ui/guided_tool/source_refusal");
                #[cfg(test)]
                {
                    self.builds.refusal += 1;
                }
                (
                    state.doc_version,
                    source.name.clone(),
                    source.copy_refusal(state),
                )
            })
            .2
    }
}
