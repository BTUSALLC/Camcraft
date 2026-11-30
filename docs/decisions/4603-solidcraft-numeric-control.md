## #4603 - The form seam's number fields use the SolidCraft kit number field

**Chosen (2026-11-30, the maintainer's decision).** Each number field of
the form seam draws with `solidcraft_ui_kit::number_field` at the
upstream pin `93b055fe` (decision 658). That is `num`, `num_feed`,
`num_narrow`, `num_by`, `num_named`, `num_feed_named`, `num_plain*`,
`num_unit*`, `int_range_row` and `layout::value_with_unit`, in mm and
through the inch lens. The adapter is `layout::kit_number_field`. The
commit policy stays CamCraft's, in `fields_numeric.rs`.

**Why now.** Upstream SolidCraft fixed the blocker of the first
evaluation (below) in the kit. #24233 and #24241: a kit number field
remembers the text it showed when it took the keyboard and the exact
value behind it. Text that is still that text gives back the exact value.
So a field that is left without typing (Tab, Enter, Escape, a click
elsewhere) keeps its value bit for bit and reports no change.

**What CamCraft keeps.** The kit field updates its value on each accepted
key (egui's default). CamCraft's commit policy (#4658) holds typed text
until Enter, Tab or focus loss. The kit API does not expose that option,
so `fields_numeric::add` gives the kit field a pending copy of the value
while the field has the keyboard:

- Typed text changes only the pending copy. Enter, Tab or a click
  elsewhere writes it to the draft. Escape drops it.
- A drag, an arrow step and an AccessKit value write the draft at once,
  as before.
- The last typed text decides a refusal. Text that the kit's
  `parse_number` refuses ("bad", "NaN", "inf") keeps the previous value
  and shows "Enter a finite number; previous value kept." The typed text
  comes from the field's own text-input event (egui `OutputEvent`).
- A pending copy ends when the draft changes under it (an undo while
  editing) or when the field is not drawn for two passes.
- The response is `changed()` only when the draft was written, so each
  page still sends its command once.

Units, precision, clamping and speed are unchanged: the mm fields use
egui's number text with the unit suffix and speed 0.1; the inch lens
shows its fixed decimals through the style's number formatter (the kit
reads its text format from there) at speed 0.1/25.4; counts keep their
range and egui's whole-number speed 0.25. The kit draws its own input
bevel with the tokens of the published theme (`theme::apply_to`, decision
655-solidcraft-full-look), as the other kit controls do, so the layout
does not change. The kit's empty row label is cleared, so the row's `labelled_by`
name and `layout::named` hold.

One behaviour comes from the kit: a decimal comma reads as a point
("1,5" is 1.5). Before, that text was refused.

**The CamCraft rule is gone.** PR 2 (decision 658) kept its own copy of
the focus-loss rule in `fields_numeric.rs` as a bridge: without it, the
re-pin red-check (`32fa8c87e`) had the four `untouched_*` tests red. This
change removes that copy. The kit field holds the rule now.

**Pinned by.**

- `tests/contour_plunge_feed.rs`: the four `untouched_*` tests (Plunge
  feed and Stock to leave; mm and inches; Tab, Enter, Escape, a click
  elsewhere; draft, live value and history bits) and the two typed-edit
  tests.
- `tests/numeric_commit.rs`: each key stays in the field until Enter (mm
  and inches), focus loss, Apply and Generate with pending text, invalid
  and non-finite text, plain, unit, feed and count fields, the inch
  sub-micron value, and (new) Escape and the decimal comma.
- `tests/stock_quick_op.rs`: the refusal disables the Add button.

**Not changed here.** About 25 direct `DragValue` sites outside the seam
(`drag_row`, `drag_sized_row` and raw `ui.add(DragValue)` calls) keep
egui's field with the kit bevel. A follow-up issue covers them. The list
and the untouched-value risk of each are in the PR series notes.

**Dropped.**

- Keep egui's `DragValue` with CamCraft's own focus-loss rule as the end
  state: a second copy of a rule that the kit now owns.
- `whole_number_field` for the counts: it adds step arrows, a look
  change that no issue asked for.
- `number_field_preserving` for the lens fields: the seam fields have no
  range, so the idle clamp does not apply.

### History: the first evaluation (2026-11-28/29)

The kit at pin `76270f28` was not used. Its number field did not expose
the commit policy, and egui's `DragValue` parsed its rounded display text
again on focus loss. A field that was left without typing wrote the
rounded value and reported a change. The fork commit `41b75bb8` fixed
that in the vendored egui for a time; the upstream pin dropped it, and
PR 2 carried the rule in `fields_numeric.rs` until this change.
