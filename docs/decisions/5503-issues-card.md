## #5503 - The Issues card under the view, its fix buttons and the Issues pill

Agent: qsmits-wkr-5503 (Opus issue worker), unattended.

**What was decided**

- The Issues card is a panel of the panel host (`Tab::Issues`, kind
  `camcraft.issues`) in the bottom zone, 172 pt high (the card header, its
  tab row and three rows). Its body scrolls in the card like each other
  card.
- The host's bottom row is full width: the side columns end above it
  (`solidcraft-panel-layout`, `allocate_layout`: the side columns get the
  height less the bottom row). No setting of the host puts a bottom card
  between full-height side cards, as revD draws it. So the open Issues
  card spans the window under the three top cards (its width bound is the
  window's, not the side cards' 900 pt). Putting it between the columns
  needs a change in the SolidCraft kit, not in this repository.
- **The default layout starts with the Issues card folded to its pill**
  (revD-3), and one click on the pill opens it (revD-1). Open, the bottom
  row takes 178 pt from the Browser and the Properties card at 768 pt: the
  Properties pages, the Machines pane and the AI Chat lost their lower
  controls (60 UI tests failed on a default-open layout, against one on
  the base, mostly controls clipped out of the shorter cards; the UX
  review of 4 Dec, finding 1, asks for the Properties page to fit). The
  pill always shows the counts as text with a glyph, so the failed and
  stale work stays on the screen. To start open is one line in
  `places::default_layout`; the maintainer can choose it.
- The rows read the one derived operation state of #5488
  (`OperationState`), the source of the Browser rows, the Browser pill and
  the Properties band:
  - `Blocked` (the tool law refuses) is a **failed** row with "Choose tool"
    (opens the operation page, where its Tool row is).
  - `PostRefused` is a **failed** row with "Open" (the page lists the
    warnings that stop the post).
  - `Stale` is a **stale** row with "Regenerate" (the existing
    `CommandKind::GenerateOperation` through `State::generate_operation`,
    the same call as the page's Generate).
  - `Review` with warnings is a **review** row; with entry notes only, a
    **note** row. Both have "Open".
  - A setup without a machine is a **note** row with "Choose machine" (opens
    that setup's Machine page).
  - A standing "Post refused" window is a **failed** row with "Show" (brings
    the window to the front). An edit does not lift it; the row adds "The
    document has changed since."
- A never generated operation is no row: generating it is the next step of
  the work, not an issue, and revD shows "never" in the Browser but no
  Issues row for it. The pill's failed and stale counts therefore match the
  Browser pill (failed = blocked + post refused), and its "not generated"
  count has no Issues twin.
- The levels show as a glyph and a word ("failed", "stale", "review",
  "note"), never as a colour alone. A failed row has the error ink and an
  error band (the status strip's alert band, #192). The inks come from the
  colour-vision palette and the theme tokens, no literals.
- The card folds to the Issues pill at the lower left of the view (the
  kit's pill, `fold_pill`, with "Unfold Issues" as its name). The kit's
  collapse button **and** the card's close both fold it: the card leaves
  the engine (which remembers its place) and the pill stands. So the
  counts of failed and stale work never leave the screen, and a refusal
  cannot hide behind a closed card (Prime Directive: refusals stay
  visible). A setup saved before this change loads without the card, so
  it shows as the pill; a setup saved with the card open keeps it open.
- The fix buttons add no command: each runs an existing command or opens
  an existing page (`actions::target`). The fold is view state.
- The card's tab row has one tab, "Issues N", from the enum `CardTab`;
  #5504 adds Jobs and Checks there.
- The #5491 stop-gap (a click on the status line opened the whole message
  in a popup) is removed, as its issue said. The strip keeps one line, its
  hover text and "Copy message". Its test went with it; the five new
  tests of `tests/issues_card.rs` keep the `#[test]` count up.

**Why**

The user wants one place for what is wrong (the info and error window in
the middle bottom, the top item of the next cut). revD (`revD-1`,
`revD-3`) draws it as this card and this pill. Reading `OperationState`
keeps one truth for every surface (#5488).

**Dropped**

- A stock-not-set row: its fix needs the setup to be active first (the
  Browser's private `focus`); left for a follow-up with #5504's Checks.
- Counting every warning on the pill (as the Browser pill does): the pill
  counts rows, so "1 to review" is one operation with warnings, and the
  row says how many.
- A separate glyph for each count on the pill (revD): the kit pill paints
  one state glyph; the counts are words.
- A pill for the closed card only (the close as a real close): it would
  let the counts leave the screen.
- An open card by default (revD-1): see above; it costs the side cards
  their height on a 768 pt screen with this host.
- Opening the card by itself when a new failed row appears: a layout
  change the user did not ask for; left as an option for #5504.

**Cost to change later**

Small. The rows are one function (`issues_card::rows::collect`); a new
cause is one arm. The fold is one file (`workspace/issues_fold.rs`).
