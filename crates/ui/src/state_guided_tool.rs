//! New-tool guide draft and AddTool dispatch, over CamCraft's own command model (#4567).

use camcraft_app::commands::{AddTool, CommandError, HolderPick};
use camcraft_app::holder_library::HolderRef;

use super::{ErrorScope, State, ToolUi, UiTarget};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Start {
    Empty,
    Catalog,
    Document,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Start,
    Cutter,
    Holder,
    Review,
}

impl Step {
    pub(crate) const ALL: [Self; 4] = [Self::Start, Self::Cutter, Self::Holder, Self::Review];
}

pub(crate) struct GuidedTool {
    pub(crate) step: Step,
    pub(crate) focus_step: bool,
    pub(crate) start: Start,
    pub(crate) source: Option<String>,
    pub(crate) draft: ToolUi,
    pub(crate) holder: HolderPick,
    pub(crate) finish_error: Option<String>,
    checked: Option<(ReviewInput, Result<Review, String>)>,
    #[cfg(test)]
    pub(crate) review_checks: usize,
}

#[derive(PartialEq)]
struct ReviewInput {
    revision: u64,
    draft: ToolUi,
    holder: HolderPick,
}

impl ReviewInput {
    fn command(&self, state: &State) -> Result<AddTool, CommandError> {
        AddTool::with_holder(
            &state.world,
            self.draft.name.trim(),
            self.draft.to_tool(),
            self.holder.clone(),
        )
    }
}

pub(crate) struct Review {
    pub(crate) number: u32,
    pub(crate) holder: Option<HolderRef>,
    pub(crate) note: Option<String>,
    pub(crate) warning: Option<String>,
}

impl GuidedTool {
    pub(crate) fn new(state: &State) -> Self {
        Self {
            step: Step::Start,
            focus_step: true,
            start: Start::Empty,
            source: None,
            draft: state.new_tool_draft(),
            holder: HolderPick::MachineDefault,
            finish_error: None,
            checked: None,
            #[cfg(test)]
            review_checks: 0,
        }
    }

    pub(crate) fn go_to(&mut self, step: Step) {
        self.step = step;
        self.focus_step = true;
        self.finish_error = None;
    }

    pub(crate) fn set_source(&mut self, source: Option<String>, draft: ToolUi) {
        self.source = source;
        self.draft = draft;
        self.holder = HolderPick::MachineDefault;
    }

    fn input(&self, state: &State) -> ReviewInput {
        ReviewInput {
            revision: state.doc_version,
            draft: self.draft.clone(),
            holder: self.holder.clone(),
        }
    }

    pub(crate) fn review(&mut self, state: &State) -> Result<&Review, &str> {
        let input = self.input(state);
        if self
            .checked
            .as_ref()
            .is_some_and(|(previous, _)| *previous != input)
        {
            self.checked = None;
        }
        let (_, checked) = self.checked.get_or_insert_with(|| {
            let _span = crate::frame_cost::span("ui/guided_tool/check_add");
            #[cfg(test)]
            {
                self.review_checks += 1;
            }
            let checked = input
                .command(state)
                .map(|command| Review {
                    number: command.number(),
                    holder: command.holder_reference().cloned(),
                    note: command.note(),
                    warning: command.warning(),
                })
                .map_err(|error| error.to_string());
            (input, checked)
        });
        checked.as_ref().map_err(String::as_str)
    }
}

impl State {
    pub(super) fn land_added_tool(
        &mut self,
        name: &str,
        command: Result<AddTool, CommandError>,
    ) -> bool {
        match command {
            Ok(command) => {
                let number = command.number();
                let notes: Vec<String> = command
                    .note()
                    .into_iter()
                    .chain(command.warning())
                    .collect();
                self.history.execute(&self.world, command);
                self.doc_version += 1;
                self.status = if notes.is_empty() {
                    format!("tool {name} added (T{number})")
                } else {
                    format!("tool {name} added (T{number}) - {}", notes.join(" - "))
                };
                true
            }
            Err(err) => {
                self.refuse(ErrorScope::Tool, format!("tool not added: {err}"));
                false
            }
        }
    }

    pub(super) fn finish_guided_tool(&mut self) {
        let Some(mut guide) = self.guided_tool.take() else {
            return;
        };
        if guide.step != Step::Review {
            self.guided_tool = Some(guide);
            return;
        }
        // Another queued action may have changed the destination since
        // Review was drawn. Show the new result before asking for Finish.
        let input = guide.input(self);
        if guide
            .checked
            .as_ref()
            .is_none_or(|(checked, result)| *checked != input || result.is_err())
        {
            guide.finish_error =
                Some("The document changed. Review the updated tool before finishing.".into());
            self.guided_tool = Some(guide);
            return;
        }
        let command = input.command(self);
        let name = input.draft.name.trim();
        if self.land_added_tool(name, command) {
            crate::actions::target(self, UiTarget::Tool(name.to_owned()));
        } else {
            guide.finish_error = Some(self.status.clone());
            self.guided_tool = Some(guide);
        }
    }
}
