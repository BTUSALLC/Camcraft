## #5229 - The workspace runs on SolidCraft's panel host; egui_dock is gone

**What was decided.** The workspace seam (`crates/ui/src/egui_app/workspace/`,
#5228) hosts SolidCraft's own `WorkspacePanelHost` (the UI kit's
`panel_runtime`) over the `solidcraft-panel-layout` placement model, with
our panes as its panels, a frame-scoped content bridge to the shell's pane
bodies, and no store of its own (setups are saved by hand, #2339). The UI
owner chose this (option A, 4 Dec 2026) over our own drawing on the raw
placement crate. The egui_dock engine, its dependency line, its licence
notice and the test harness's exception for its unnamed resize handles are
removed.

**New direct dependency.** `solidcraft-panel-layout` (crates/ui/Cargo.toml),
git-pinned at the kit's SolidCraft rev 93b055fe. It was already in
`Cargo.lock` through `solidcraft-ui-kit`, so no new crate enters the build;
the lock only gains the edge and loses egui_dock and its private crates
(`duplicate`, `heck`, `proc-macro2-diagnostics`). Pure Rust, wasm-safe.
Rebuilds: camcraft-ui and what depends on it. The merge needs the
maintainer's decision (a new direct git dependency).

**Behaviour that changes** (each is the kit's placement model):
- The 3D view is no card: no "Viewport" tab, no tab bar, no edge. It is the
  room the docked cards leave (right of the left column, left of the right
  column, over the bottom row); a floating card floats over it. revD's
  open-view tab bar and the 3 pt edge gap are gone.
- No free split trees. Cards live in a left and a right side zone (columns
  of stacked cards), a bottom row, or float. A tab can be dropped only on
  a card (section) or a zone edge, not on any leaf of a tree.
- Widths are points, not shares: a card keeps its width when the window
  is resized; the default widths are the old shares at the 1366 pt
  reference window (Browser 229, Properties 296). The tool library window
  now opens left of that default Properties width.
- Card chrome is the kit's: a header one control high (28 pt; the kit's
  default form header is 32) with the tabs, the "..." panel menu, the fold
  (collapse) button and the close button. The old tab context menu and
  its "Eject"/"Hide tab bar" items are gone; the kit's panel menu stands
  in for them. Native pop-out windows are off (single-OS-window law).
- Folds: the fold arrow is the kit's collapse button. A side card alone in
  its column becomes a pill on the view (#5230) and leaves the engine
  (each tab's place kept by the engine's own placement memory); the open
  width is kept on our side (`PaneFold`), since the engine has no such
  memory. A stacked card, a bottom card or a float keeps the kit's
  collapsed header strip. Where no pill fits, the side card stays as that
  strip; at a 130 pt window the kit lays the strip past the window edge,
  so the View door is then the way to unfold it.
- Saved setups are the engine's versioned, bounded `LayoutEnvelope` under
  the mark `camcraft_layout: 2`. A folded card is saved collapsed at its
  open width.

**Old saved setups.** A one-way converter (`workspace/convert.rs`) reads the
egui_dock 0.22 serde JSON that older builds saved (no egui_dock code): panes
left/right of the view become side cards (stacked panes share a column with
their old heights, side-by-side panes get a column each, at their old
width); panes over/under the view go to the bottom row (no top row exists);
floats keep their place and size; tabs, active tab and (with the #4483 fold
mark) the fold and open width carry over; the retired Tool library tab is
dropped. A setup with no view, two views, a floating view or a pane twice
is refused by name and the default layout stands. The load never rewrites
the setups file, so the old entry stays readable by an older build (the
read-only fallback); a save writes the new form. Pinned by real setups that
the stack base's own `Workspace::save` wrote (`crates/ui/tests/fixtures/
egui_dock_setups/`).

**Two kit rules we work around (findings for SolidCraft, not changed).**
- While any egui modal is up, the host's commit (`finish`) cancels a
  gesture and requests one more frame on every frame, so the window never
  rests. We run `finish` on the modal's first frame and skip it until the
  modal closes.
- The kit's card titles need its weight font families; a context without
  them panics in text layout. The engine binds them over the fonts in use
  (`with_weight_families`) and skips one frame instead.

**Dropped.** Our own drawing and interaction over the raw placement crate
(option B): a second docking UI to keep. Keeping egui_dock as a fallback
engine: two engines behind one seam, and revD wants the kit's cards.

**Cost to change later.** The seam keeps every caller engine-free; another
engine is again one implementation plus a converter from `LayoutEnvelope`.
