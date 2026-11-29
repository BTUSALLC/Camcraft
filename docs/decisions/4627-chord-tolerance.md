## #4627 - Separate chord tolerance from cusp height

**What was decided.** The 3D and finish operations may state a chord
tolerance. The field appears on 3D Finish (Finish3D) and on the
scallop-law kinds Contour5D, Parallel5D, Swarf, AdvancedSwarf, Flow5D,
RotaryContour and RotaryParallel. Rotary Flow (RotaryFlow) has no chord
field. The verify-only kinds, 2D Contour, drilling, probe and turning
are unchanged. The project key stays `chord_tolerance`; `None` means
Auto.

**The Auto value.** `chord_budget` returns a stated finite positive
value as the user wrote it. Absent, it returns a quarter of cusp
height. That is the split the ring arc fit and the march's chord
bisection have always used. Auto therefore emits the same moves as
before this field existed, byte for byte.

**Fit limits and the cap.** Every ring fit uses
`chord_budget(p).min(p.tolerance * 0.25)`. A coarse stated chord cannot
bypass the quarter-cusp envelope; a finer stated chord still tightens
the fit. The Contour, Project and Flat shadow march reads the same
capped resolved budget. The raster keeps its own cap of 0.005 mm, and
rotary arc conversion can still limit the field's effect there. The
cap protects the posted program from the gouge a coarse chord would
otherwise leave at a corner.

**Why the project version advances on save.** A stated chord changes
the posted moves. A v84 reader would drop the field and post moves
different from the ones the author saw. So every file this build saves
says v85, and a v84 reader refuses it. PR #4379 also takes v85. This PR
waits for #4379 to land, then steps to the following rung (v86) in a
merge-time refresh. No hand rewrite of the v85 code is made here.

**What was considered and dropped.** Letting a coarse chord ride the
stated value exactly was dropped after the tilted-wedge probe measured
a gouge that grew with the chord. Taking #4379's branch into this PR
was dropped: the WAIT option keeps this review on one format rung.

**Cost to change later.** Low for the cap and the UI row. A later
format step must move `PROJECT_VERSION`, the example project and its
stamp together.
