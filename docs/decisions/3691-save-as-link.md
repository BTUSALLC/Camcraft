## #3691 - Save into another folder keeps relative model links on their files

**What was decided:** the first of the two behaviours the issue offers. The
stored path changes so that the link still reaches the same file.

- Before a save to a project file in another folder, the new command
  `RebaseModelLinks` writes each relative link again, relative to the new
  folder (`parts/x.stl` saved from `old/` into `new/` becomes
  `../old/parts/x.stl`). The parts are joined with `/`, which each system
  reads. When no relative path joins the two folders (another drive), the
  link becomes the absolute path.
- Absolute links, the recorded SHA-256 and a save into the same folder do
  not change. A project that was never saved has no folder to read a
  relative link against, so its first save changes nothing.
- The rewrite is one history step (Everything Is a Command), executed just
  before the file is written; the save then marks the history clean. Undo
  after the save puts the old text back, as for any step.
- A failed save undoes the step, so the links stay right for the project
  file that is still current.
- One law for each save door: the window (`State::save_project_path`) and
  the script and MCP save (`cam.save`, `save_project`) both call
  `model_link_rebase::save_rebased`. The status line of the window says how
  many links it wrote again.

**Dropped:**

- A message only ("the link is relative to the old folder"). It names the
  cause but leaves the user to fix each link by hand.
- Absolute links at each save. A project folder that moves as a whole (a
  copy to another computer, the catalog cases) needs relative links.
- A rewrite outside the history (`execute_ephemeral`). Then the undo of an
  earlier link command would bring back a text that names no file, and the
  change would be the one model field that the history does not see.

**Cost to change later:** small. The law is in one function and one
command; a setting for "absolute links" would be a branch in `link_from`.
