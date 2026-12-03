## #5232 - Application bar: the kit bar with the CamCraft menus and one document tab

**Chosen:** the menu bar is now SolidCraft's kit application bar
(`solidcraft_ui_kit::app_bar::show`), drawn by
`crates/ui/src/egui_app/panes/app_bar.rs`. The parts:

- The CamCraft logotype (`assets/logo`) and the name "CamCraft" at the left.
- Home (the start page toggle), then the kit's File button. A click on File
  opens the table's File menu in an egui menu popup.
- The quick actions Save, Undo and Redo in the kit's quick slots. CamCraft
  draws them with its own PNG glyphs (`icon-save`, `icon-undo`,
  `icon-redo`). Their AccessKit names are "Quick Save", "Quick Undo" and
  "Quick Redo", because the ribbon cells keep "Save", "Undo" and "Redo".
- The other five menus (Edit, Setup, Operation, Inspect, View) and one
  document tab in the space that the kit leaves for the document tabs.
  The tab shows the project file name, or "Untitled", with `*` for unsaved
  changes.
- At the right: the Donate pill, Settings, Help and the kit's report
  button, named "Feedback" (icon only).

Each click goes to the path that it used before. Menu rows and quick
actions run `run_direct`. Home and Settings toggle their view state. Donate
opens the same link through `browser_open`. Feedback opens the existing
Report an issue window. Help opens the user guide folder on GitHub. The bar
adds no command.

The bar keeps exactly the height of the menu bar before it (one control
row), not the kit's 34-point title bar. With 34 points the Machine page
buttons did not fit at 720 px.

Review of the screenshots: a first head made the bar at least as tall as
the kit's 26-point items. That took 4 points from each page, and at
1366x768 the Boundary row of the 2D Contour and 2D Pocket pages went under
the page footer. Now the bar is the old height again. The kit's items
centre on the bar, and the panel clips them to it. The items that the app
draws itself (the quick actions, the document tab) take the bar's height.
Dropped: a smaller ribbon to win the 4 points back (it changes every
page's ribbon), and kit items of our own size (the kit sets them).
`layout_window_app_bar_keeps_the_menu_bar_height` pins the height and the
Boundary row.

The kit paints the name and the pill label in its semibold face. A context
without that face (a bare test harness) gets the mark and an unlabelled
pill, not a panic.

Home, Donate and Settings left the ribbon's top band. The update notice
keeps the band's right end.

**Why:** the issue asks for the kit component, the same commands, a new
place for Home and Donate, and a document tab. The kit bar has one File
button and no slot for more menus, so the other menus go into the tab
space, before the one document tab.

**Findings:**
- The kit paints its glyphs from the host's icon set. A master must be an
  SVG on a 64-unit grid with absolute `M L C Q A Z` paths. The Tabler
  masters in `assets/ui/svg/` use a 24 grid and relative paths, so the kit
  cannot draw them directly. `layout/kit_icons.rs` now has our own 64-grid
  strokes for `home`, `settings`, `help`, `bug_report`, `heart` and
  `close`. The quick actions show that the bar can show CamCraft's PNG
  glyphs in its app-owned slots.
- The kit gives its File button the name "File" and its gear no name. The
  bar sets the AccessKit names "File menu" and "Settings" on the kit's own
  widget ids, the same method that the menu titles use.

**Dropped:**
- Keep egui's menu bar for all six menus inside the bar. The kit's File
  button cannot be hidden, so the bar would show File two times.
- The kit `TabStrip` for one tab. It adds rename, reorder, close and a tab
  menu that one document does not use.
- Keep the Tabler `home` and `heart` PNG slots. Nothing draws them now, and
  each asset in `assets/ui/` must be drawn, so the two slots, their PNG and
  SVG files and their notices are removed.
- A Help menu. CamCraft has no help pages in the app; one link is enough
  until it has them.

**Cost to change later:** small. The bar is one module and its helper.
Another document tab needs the kit `TabStrip`. A Help menu replaces the
link in the `BarAction::Help` arm.
