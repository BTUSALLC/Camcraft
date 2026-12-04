## #1449 - "Pre-drilled only" on the 2D Pocket

**What was decided**

- The choice is a second flag, `Approach::predrilled_only`, beside
  `Approach::predrilled`. It is `false` by default. The project file and
  the MCP DTO write `predrilled_only` only when it is on. The stamp gets
  the byte `0xCF` only when it is on. Thus each stored operation keeps its
  digest and its file text.
- The flag is read only with pre-drilled entry. The door
  (`OpParams::is_sane` and `named_refusal`) refuses the flag without
  pre-drilled entry, and refuses it on each kind that is not the 2D Pocket.
  The texts are `PREDRILLED_ONLY_NEEDS_ENTRY` and
  `PREDRILLED_ONLY_POCKET_ONLY`.
- A refusal stops the whole operation. No toolpath is stored, so nothing
  posts. The refusal uses the path of the other entry refusals: the note
  prefix `approach::PREDRILLED_ONLY_REFUSAL`, which `approach::refusal`
  reads and the pocket generator returns as its error.
- Three places refuse:
  1. The application, when no hole is proved for the pocket
     (`predrilled_entry::only_refusal`). The text repeats the reason of
     each hole that was left out, with its numbers.
  2. The level entry (`machining2d::predrilled::unserved`), when no proved
     hole serves that level. The text has the level Z and the same reason
     that the note gives without the flag.
  3. The pass link (`ladder_links::pass_link` and the descent without a
     certified area), when the next pass start is in material that the path
     did not clear. That is a second piece of the area. Without the flag,
     the pass link plunges, helixes or ramps there.
- With the flag on and a proved hole for each level, the path is the same
  as without the flag, move for move. Tests pin this in `motion` and `app`.
- The UI switch "Pre-drilled only" is in the group "Entry positions
  (pre-drilled)". The group hides it while the group is off. When the user
  turns the group off, the draft turns the switch off too, so Apply does
  not meet the door refusal.

**Why**

- The issue says: "Regions with no entry position keep the helix or ramp,
  or are refused if the user chose pre-drilled only". A user who sets the
  choice does not want the tool to enter material in a different way. A
  silent helix or ramp would break the Prime Directive rule that a choice
  is never dropped without a diagnostic.
- A second flag keeps each reader of `predrilled` unchanged. The open
  slices of this issue (Slot, 2D Adaptive, 3D Pocket) read that flag. An
  enum in its place would change each of those readers and each stored
  file.
- A refusal of the whole operation is the stricter reading. An operation
  that cuts one piece and leaves a different piece is a part result that
  the user cannot see in the posted program.
- The pass link is refused because a plunge into material there is an
  entry that no hole serves. The first slice re-seats the plan on one hole
  only, so a second piece has no entry position today.

**Considered and dropped**

- An enum `Off / Preferred / Only` in place of the two flags. Dropped: it
  changes the file key and each reader, and it conflicts with the open
  slices.
- To skip a piece that has no hole and cut the others. Dropped: the user
  gets a program that leaves material without a refusal.
- To let the pass link enter a second piece down a second proved hole.
  Dropped for this slice: it changes the posted path of each pre-drilled
  pocket that has the flag off. It stays as remaining work.
- A refusal at the post only. Dropped: the generator already has the
  refusal path, and the operation must show the diagnostic when it is
  generated.

**Cost to change later**

- If a later slice gives each piece its own hole, the pass link refusal
  becomes less frequent. The flag, the file key and the stamp byte stay.
- If the other kinds (Slot, 2D Adaptive, 3D Pocket) get the choice, each
  kind adds its refusal in its own generator and is removed from the
  door's `PREDRILLED_ONLY_POCKET_ONLY` check.
