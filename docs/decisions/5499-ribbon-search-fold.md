## #5499 - Ribbon command search and Fold / Open (revD slice 7a)

**Decided.**
- The command search lists the commands of the tabs of the document's machine mode (`tabs_for`, `tab_plan`), each once, in tab order. It finds a command by its name, its tab, its group, its operation kind label and section, and the words of its command table row (id, menu text, menu). Rank: name starts with the text, a word of the name starts with it, the name holds it, then the other words. At most 8 rows.
- A row runs through `run_direct`: the command path of the button, except that Model and Open go straight to their file dialog (their recent-files list hangs under a button that the active tab may not show).
- A disabled command is listed disabled. The row shows the reason of its button (`disabled_reason`, the browser refusal, or the Create tip) where a live row shows its place. Enter on it runs nothing and writes the reason on the status line.
- The field and the rows are the kit's `CommandSearch::field`, `CommandSearch::sheet` and `MenuItem::search_row`. They take plain data, so no CamCraft field is drawn.
- `S` with no widget focused opens the search; its key event and text event are dropped, so the letter does not land in the field. Esc clears and closes. Focus that leaves the field closes it, unless the pointer is over the list.
- Fold keeps the tab row; the panel height is `ribbon_panel_h_for(.., folded)` (tab row and gaps), so the view gains the command row. The fold state is `RibbonView::folded`: view state, kept for the session.

**Why.** A user must find a command without knowing its tab. The kit already has the field, so the slice reuses it. A folded ribbon gives the view room, as in revD-3.

**Dropped.**
- The issue text says the fold state is kept in the user preferences. The brief of the work says "remembered per session". This PR keeps it per session; a preference key is a small later change (the state is one bool).
- A search by "menu path" of the menu bar: the table's menu title is a keyword, but the menu bar's submenus of operation kinds are not listed apart, since each kind is already a command of its section tab.
- Commands that have no ribbon button (Copy, Paste, Quit, Settings, Toggle projection) are not listed: the search covers the ribbon's tabs.

**Cost to change.** The ranking and the entries are one file (`panes/ribbon_search.rs`). The preference key needs a settings field and one read at start.
