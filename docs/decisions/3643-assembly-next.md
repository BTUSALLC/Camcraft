## #3643 - A boring bar in a VDI sleeve on the lathe

**Plan (the next step after PR #5188).** The open items of #3643 were: a
command that clears a component's mesh body, the boring-bar overhang in a
sleeve, and #1041. This step takes the sleeve: a turning stack whose root
is a VDI sleeve with a round bore, a boring bar in the bore, and an insert
in the bar's seat. Before this step the app refused each VDI root by name,
and the resolver could not derive an orientation for it.

**Decided.**
- One reader of the stack's shank, `camcraft_tools::lathe_assembly::shank_of`,
  gives the station and the side (OD holder or boring bar). The resolver's
  orientation derivation and the app's station both use it, so the two
  cannot disagree.
- A rectangular shank root is an OD holder across the spindle; a round or
  Weldon shank root is a boring bar along it (both as before).
- New: a VDI root whose CSW coupling is a round or Weldon bore is a
  boring-bar sleeve. The stack is on the axial station, and the
  orientation derives as for a bar root (3, 4 or 8 by the seat's hand and
  the insert). The spindle chain places the bar's MCS at the sleeve's
  bore port frame (on the sleeve's nose face). The sleeve states no bore
  stop, and the resolver uses none.
- The station is stated only when each port that a child sits on runs
  along the sleeve's own +Z. A bore across the sleeve, or one that points
  back, is refused by name (`OffAxisBore`: the sleeve and the port).
- A VDI block (a rectangular pocket) stays refused by name: radial or
  axial is not stated by the coupling.
- The collision body is unchanged in kind: the bands are read on the
  bodies of the whole stack (sleeve and bar together), the insert plate is
  left out, and each existing refusal (`BodyPastEdge`, `TipAway` and the
  other clearance refusals) applies. A bar turned so its body stands past
  the cutting line is refused by name.
- The bands are read on every body of the stack or on none (pre-review
  of PR #5426). When one non-insert component states a lathe body, each
  other non-insert component must state one too; a component with no body
  is refused by name (`NoBody`). Before, it was skipped in silence: a
  sleeve with no body under a bar with a body gave bands from the bar
  alone, so the sleeve (the widest obstacle) was not judged. Rule: every
  component that the clearance depends on is each component except the
  insert, because each one stands in the turning frame next to the part.
  Two stacks keep their behaviour: a stack where no component states a
  body has no bands (as before: the tool has no lathe body and is drawn
  and judged as a bare turning tool), and a holder with only its root body
  and the insert is unchanged (the insert plate is judged by its cut
  model, never by the bands).
- A sleeve port with no frame is not judged by `shank_of`; the spindle
  chain refuses that mount by name (`MissingFrame`). A test pins it.

**Why.**
- A boring bar in a VDI sleeve is the common way to hold a bar on a
  turret lathe. The tools-crate test already resolved it with a stated
  orientation; only the station and the orientation were missing in the
  app, which cannot state an orientation for an assembled tool.
- The check on the bore direction keeps the station a fact of the
  geometry, never a guess: a station that does not match the bore would
  place the tip and the bands wrong.

**Dropped.**
- A command that clears a component's mesh body (the follow-up named in
  `3643-component-mesh-picker.md`). The row keeps no copy of the body
  that the mesh replaced, so a clear can only drop the record (and leave
  the mesh body with no source) or restore a library copy, which
  `SyncDocumentComponent` already does. A clear needs a decision about
  the restored body first; it stays open on #3643.
- A set overhang of the bar out of the sleeve (`Mount::projection_mm` on
  the bar). The spindle chain gives a stickout only to a solid tool,
  measured to its cutting tip; a bar's overhang needs its own reference
  (the CRP of the seat) and its own refusals. It stays open on #3643.
- A VDI station from the turret (radial or axial VDI blocks): the
  document does not state the turret yet.
