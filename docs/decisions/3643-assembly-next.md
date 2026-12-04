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
  the insert).
- The bar sits on the sleeve's stated bore stop (review of head
  `a274e98e2`, BLOCKER 1). Before, the spindle chain put the bar's MCS on
  the sleeve's nose face and ignored a stated stop: the whole bar hung out
  of the bore and the bands put the sleeve too far from the tip (a bar
  50 mm in read 50 mm too far). Now the resolver moves the bore's frame
  the stop depth up the bore before it places the stack
  (`lathe_assembly_sleeve.rs`). A bar (any child of the sleeve that is
  not a solid tool) with no stated stop is refused by name
  (`SleeveSeat`), and so is a stop so deep that the cutting point sits
  in the sleeve. A solid tool in the bore stays with the spindle chain,
  which already seats it on the stop.
- A bar turned in its bore takes the cutting point off centre height
  (BLOCKER 2: 5 degrees with the insert 17 mm off the bar axis is
  1.48 mm). Every lathe assembly is now refused by name (`OffCentre`)
  when its tip is more than `CENTRE_TOL` = 0.01 mm off the turning plane
  (the plane of the spindle axis and the station's radial direction,
  through the root's origin). Why 0.01 mm: an offset `e` turns a radius
  `R` about `e^2 / 2R` too large and leaves a pip of about `e` at the
  centre; at 0.01 mm that is under 0.00005 mm on any radius of 1 mm or
  more, and the pip is within a facing finish. A larger limit lets a
  wrong seat frame through; float dust is far below it.
- The insert's parent (the bar) runs along the sleeve's axis also when an
  adapter stands between them (SHOULD-FIX): its placed frame is judged
  against the root's +Z, and a bar across it is refused by name
  (`OffAxisBar`). Before, only the root's own ports were judged.
- `shank_of` and the sleeve law moved to `lathe_assembly_sleeve.rs`
  (NIT: `lathe_assembly.rs` was near the 400-line limit).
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
  Until it lands, a bar that states an overhang is refused by name
  (`SleeveSeat`: state the bore stop instead), never ignored.
- A VDI station from the turret (radial or axial VDI blocks): the
  document does not state the turret yet.
