# 1119 - machine editor window: names are guarded by a sweep

- Chosen: add a sweep test over the machine editor window and the file editor, and make the shared `unnamed_inputs` helper check check boxes too.
- Why: the stacked PR #5379 puts the machine pages on the form seam, and the seam already names every input. The sweep shows no unnamed input is left, so no widget code changes. The sweep keeps it so.
- Dropped: a second naming mechanism (the form seam is the one mechanism); a code change with no failing input to fix.
- Not covered here: the tool library list, the tool shape window, the `tests.rs` scaffold text box and the dock splitters stay open on #1119.
