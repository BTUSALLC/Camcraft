## #5181 - An open notch is cut past its open edge, 2D and 3D Pocket

**What was decided.**

- 2D Pocket (and its roughing twins) on a picked part floor: each edge of
  the picked area where the part stands nowhere at or above the lowest
  cutting plane is an open edge. The area grows a strip past each open edge.
  The strip is the tool radius plus the stock to leave deep. The pocket
  region law then removes the part material from the strip again, so the
  strip adds only air. The new module is `operation/open_pick.rs`.
- An open edge must also have part material under the floor on the area's
  side. Thus an area that already reaches out into the stock (the #1762
  open band, closed by the stock outline) does not grow, and the band
  keeps the tool between its walls.
- The growth applies only when the pick has one or more walls. The top face
  of a part has no wall, so it stays as picked.
- 3D Pocket with a selection source: its region is already the silhouette
  of the picked part (`region_core`), as for a whole-model source. The
  #1749 open-side law (`open_side::open_footprint`) now applies to a
  selection source too. Before, it applied only to a whole-model source.
- The width check is unchanged. It now reads the grown area, so a notch
  wider than the tool fits, and a notch narrower than the tool is still
  refused by name.

**Why.** The mouth of a notch cut into the part's side is air. When the
picked area ends at the mouth, the tool radius inset closes it like a wall.
A 3.5 mm notch with an R1.75 end and a 3 mm tool then has no centre area,
and the op is refused, although the tool fits.

**What was dropped.**

- Reuse of the recognizer's wall flags (`recognize::walls`). The recognizer
  reads the model in its own world placement, and the selection walk reads
  it in the setup frame. A probe of the part material in the selection's
  own frame has no such mismatch.
- Growth of the whole picked area by the tool radius, with the part
  material taken out again. That changes the region of every closed pocket
  by a boolean round trip, so the goldens move by noise. The probe grows
  only the open edges, and a closed pocket keeps its exact region.
- A fixed strip length without the tool. The centre must reach the open
  edge, so the strip needs the tool radius. The preview reads the op's own
  tool for the same reason.
- A separate 3D law for a picked floor. The 3D Pocket region of a selection
  is the part silhouette, not the picked floor, so the existing #1749 law is
  the correct one.

**Cost to change later.** The probe constants (`PROBE`, `PROBE_DZ`,
`OPEN_FILL`) are in `open_pick.rs`. The 2D strip length is in
`selection::selection_region`. The 3D change is one source match in
`open_side::open_footprint`.
