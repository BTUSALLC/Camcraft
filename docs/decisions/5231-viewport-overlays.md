## #5231 - Viewport overlays (revD slice 5)

**What was decided.**
- The Display pill is the existing bottom ribbon with round ends and a
  `Toolbar` node named "Display pill". It keeps all thirteen buttons, in
  the same order and with the same effects. The Display menu button still
  flips `display_menu_open`, as before.
- The hint line sits centred under the pill, in an 18 px row. The pill moves
  up by 14 px to make that row. The text is now "Left pick, drag orbit,
  middle pan, wheel zoom, F fit all". It is always shown. While a drag runs,
  it shows the mode word ("orbit", "pan", "zoom"), as the old corner legend
  did. The old bottom-right legend is gone.
- The heights key card sits at the top-left of the view. It starts 38 px
  from the top, which keeps room for one folded-pane pill of slice 4
  (#5230: inset 8, height 24, gap 6). It shows a line sample in each
  plane's colour, the plane's name and its value. If it would meet the
  view cube or the Display pill, it is not drawn.
- The in-scene corner tags of the height planes stay. They say where each
  plane is; the card says what each colour means.

**Why.** The issue asks for no change to the commands behind the buttons.
Nine of the thirteen buttons (pick-through, Move, Rotate, projection,
orbit/pan/zoom, axes) have no other home in the view yet. To remove them
from the pill would remove functions. All overlays are view state, so no
command is needed (root AGENTS.md, "Everything Is a Command").

**Dropped.**
- A pill with only the Display menu and four view buttons. This needs a new
  home for the other nine buttons first (a follow-up when revD gives one).
- Dash patterns for the plane lines (gap analysis item C). The scene draws
  solid lines, so the key draws solid samples to match.
- A cache for the key rows. `interact::height_planes` already runs each
  frame for the in-scene tags (`overlay_labels`); the card adds one more
  call, named `ui/viewport.heights_key` for the frame-cost probe. A shared
  cache for the two readers is a follow-up.

**Cost to change later.** Low. The pill radius is `viewport_bar::pill_radius`,
the hint row is `viewport_bar::HINT_ROW`, and the card is one module
(`egui_app/heights_key.rs`). When slice 4 lands, `PILL_ROOM` can read the
pill constants and the count of folded left panes.
