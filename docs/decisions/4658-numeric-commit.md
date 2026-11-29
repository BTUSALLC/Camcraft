## #4658 - Commit numeric text on Enter or focus loss

**Decided:** Use one shared helper around egui `DragValue` with
`update_while_editing(false)` for the unit lens, plain numbers, counts,
and unit-suffix fields. Keep typed text in egui's edit buffer until Enter
or focus loss. Preserve the operation page's existing Apply workflow,
which sends `EditOperationParams` and supports undo. Facing's extension
uses the same numeric path, so a temporary typed `0` cannot write its
Off sentinel while the distance is still being edited.

Keep egui's whitespace and Unicode-minus parsing behavior. Refuse invalid
and non-finite numbers with the visible message "Enter a finite number;
previous value kept." The previous numeric value stays in the draft.

**Why:** egui already owns a text edit buffer and the required commit
behavior. Delaying the draft update prevents the unit conversion and
display formatter from replacing the user's text after each key. The same
policy covers both bundle members without separate Facing logic.
Existing UI tests that intentionally committed typed values now send
Enter or lose focus before asserting the changed draft.

**Considered and dropped:** A separate text editor would duplicate egui's
focus, keyboard, and drag behavior. Per-control patches would leave other
numeric fields inconsistent. Applying document commands on each numeric
commit would change the page's established Apply workflow and undo scope.

**Cost to change later:** The commit and refusal policy is localized in
`fields_numeric.rs`. A different policy must rerun the numeric commit,
Facing extension, invalid-input, unit-lens, and existing UI command tests.
