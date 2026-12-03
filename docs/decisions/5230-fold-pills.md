## #5230 - Folded cards show as pills (revD slice 4)

**Decided.**
- A folded side pane (Browser, Properties) shows as a pill at its own top
  corner of the view. The Browser pill is at the top left. The Properties
  pill is at the top right, under the view cube, so it never covers the
  cube. Pills on the same side stack down. One pill takes at most 40 % of
  the view width, so the two corners never meet. A part that does not fit
  is clipped; the tooltip keeps all of it.
- The pill keeps the chip's accessible name (`Unfold <title>`, role
  Button). The pill says the pane title, the open operation (Properties)
  and the state line of #4483 as text with a glyph (`fold_state`).
- The fold mechanism of #4483 does not change: the folded pane is still
  held at `CHIP_WIDTH` by the split fraction, and the fold state still
  rides the saved panel setups. The strip is empty now; the dock's fold
  arrow stays in it.
- The fold stays view state, not a command. A click on the pill unfolds
  the pane and adds nothing to the pending queue or the history. Reason:
  #4483 decided folds are view state (`layout/fold.rs`, pinned by
  `assert_no_commands`), and the issue says "View state stays view
  state". The dispatch brief asked for "one undoable command"; the code
  had no fold command to keep, and a new one would change #4483. Left for
  the maintainer if he wants fold in the undo history.
- When the view has no room for a pill (a very small window), the pane
  keeps its #4483 chip in the strip, so the unfold button never goes.
- The pill draw is in `camcraft-ui-kit` (`pill.rs`, plain rects and text);
  the dock and state reads are in `crates/ui` (`workspace/fold_pill.rs`). Kept
  apart from the floating frame of slice 3 (#5228), which moves the fold
  state onto the workspace seam later.

**Dropped.**
- The Issues pill: there is no Issues card yet (slice 10 of the roadmap).
- Pills at the bottom corners: the viewport control ribbon is there.
- A fold command with undo: see above.
