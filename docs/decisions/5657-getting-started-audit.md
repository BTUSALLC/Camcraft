## #5657 - Check the getting-started guide against the shipped interface

**What was decided:** Correct the guide from the current command table, ribbon
plan and workspace requirements. Keep the example project names and program
excerpts unchanged. Name keyboard shortcuts with Ctrl and Cmd in separate columns.

**Why:** The guide still describes earlier import keys and ribbon groups. A new
user must be able to find the command that each instruction names. The workspace
now requires Rust 1.95. Graphics settings and theme preferences must also be
described at their current locations and with their actual history behavior.

**Considered and dropped:** Do not change application behavior to match old guide
text. Do not infer a feature from a machine-file spelling alone. Check the parser
and the visible machine-mode list before changing the stated support. Do not
replace project tool names with prose names that the project does not show.

**Remaining scope:** This PR corrects four pages that do not overlap PR #5697.
The section index was read without a correction. The three walkthroughs still
need their complete audit and beginner tool-choice explanations. Their edits wait
for the held cross-fork overlap to be resolved. This PR uses `Refs #5657` and does
not claim to close the section audit.

**Cost to change later:** Update the relevant guide page when a command, shortcut
or workflow tab changes. Keep the example projects and their documentation in
agreement when a walkthrough changes.
