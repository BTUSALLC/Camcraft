## #4480 - A stored Failed state for an operation

**Decided.** A refused generation writes a `GenFailure` record (reason,
spot, the stamp of the inputs it read) on its operation through the new
command `RecordGenerationFailure`: one undo step, as a successful
generation is. `status_of` reads the new `OpStatus::Failed` first while the
live stamp equals the record's stamp. A successful `GenerateOperation`
removes the record (its undo puts it back). The one derived state of #5488
(`OperationState`) maps it to the word `Failed` with the reason, so the
Properties band and pill, the Browser row and pill read it from one place.
The post gate refuses `Failed` by the reason. The old cache stays on screen
for reference, worded "N moves from an earlier run, not current".

**Choices where the design note leaves one.**

- *Where the record lives.* A separate optional component, not a field of
  `Operation`: every literal and comparison of `Operation` stays as it is,
  and `still_current` of a background generation is unchanged.
- *The stamp of a background failure.* The record takes the stamp that the
  run read when it staged (`StagedGeneration::inputs_stamp`), and is
  written only while the operation still has that stamp
  (`RecordGenerationFailure::for_inputs`). A failure is a record about the
  inputs that it saw, so a run that fails on old inputs after an edit
  records nothing for the new inputs (the refusal line still shows). This is
  the rule of the success path (`still_current`).
- *Inputs that cannot be stamped* (for example the stock is gone): the
  record holds no stamp and applies while the live stamp is also missing.
- *The same failure twice* is no new undo step (a dead Ctrl+Z).
- *Order of words.* The live tool gate ("Blocked") stays before "Failed"
  (the design note: the tool gate is a live check before generation).
- *Project file.* One optional key `failure` on the operation; no key when
  there is no record. No `PROJECT_VERSION` step (the design note's Rule 5
  asks for one; this PR skips it on purpose, and an ASK to the maintainer
  is posted on #4480): the absent-field precedent
  of `area`, `coolant` and `after`, so each file without a failure keeps its
  bytes and older files load unchanged. An older reader ignores the key and
  shows the operation as before; it then reads Stale (the post refuses it) or Ok for
  the same inputs as its cache, so nothing wrong posts. A spot that is not a finite
  point is refused on load.
- *MCP.* `get_job` and the operation list say `"status": "failed"` and add
  the key `failure` (message, spot) only for a failed operation. The
  TypeScript type `OpStatus` gains `"failed"`.
- *Delete.* Undo of a delete brings the record back with the operation.
- *Regenerate all* still takes only Stale operations: a failed one would
  fail again on the same inputs.

**Dropped.** A field on `Operation` (touches every literal); a version step
(no reader needs it, and it changes the bytes of every file); recording the
failures of MCP `generate` and of Regenerate All in this PR (MCP keeps its
refusal text as the note says; both can write the same command later).
