## #4498 - The menu bar is the revD set, from the command table

**Decided.** The menus are File, Edit, View, Operations, Window, Help (the
revD mockups). Each table command is on exactly one menu (the table's
`menu` field), none was removed, and no shortcut changed.

| Menu | Rows |
|---|---|
| File | New, Open…, Save, Save As…, Import model…, Post…, Settings…, Quit (as before) |
| Edit | Undo, Redo, Copy, Paste, Delete (as before) |
| View | Panels (submenu), Theme (submenu), then Frame, Toggle projection |
| Operations | one submenu for each catalog section, then Generate |
| Window | Setups, Stock, Origin, Tools, then Paths, Simulate, Deviate |
| Help | Tips, User guide (also under the kit's Help button) |

**Why.** revD names these six menus. The old Setup and Inspect menus held
the pages and views that a "Window" menu lists in a desktop CAM tool; Frame
fits the view, so it is a View row. View > Panels and View > Theme are
submenus (the issue's item 1) that show the rows of the ribbon's View and
Theme doors and file the same layout requests and commands. The "…" rule
holds for them: "Panel setups…" and "Browse…" open a dialog, nothing else
ends with it.

**Dropped.** Help has no table row: Tips and User guide are not commands
today, so Help draws them from one shared function (no new `Cmd`). The
ribbon's View and Theme doors stay as they were. Panels and Theme in the
View menu do not open those ribbon popups any more.

**Cost to change.** Move a row by editing its `menu` and `group` in
`panes/table.rs`; the tests name the set and the order.
