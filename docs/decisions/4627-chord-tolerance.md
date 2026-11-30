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
the posted moves. A reader below this rung would drop the field and post
moves different from the ones the author saw. So every file this build
saves says v88, and a v87 reader refuses it. The first draft took v85;
main then took v85 for DXF recipes (#3194) and the conditional v86 for
part-in-spindle mode (#3406). #4379's radial heights then took v87, and
its door there maps a v86 file down and drops unknown keys - the same
silent loss this rung must not repeat. The merge-time refresh steps this
field to v88, the next rung above all of them, and steps the example
project with it. The posted program stays byte-identical.

**What was considered and dropped.** Letting a coarse chord ride the
stated value exactly was dropped after the tilted-wedge probe measured
a gouge that grew with the chord. Keeping this PR on v85 was dropped at
the merge: main owns v85 and v86, so a shared rung would let an old
reader drop a stated chord without a refusal.

**Cost to change later.** Low for the cap and the UI row. A later
format step must move `PROJECT_VERSION`, the example project and its
stamp together.
