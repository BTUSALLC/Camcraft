## #4735 - 2D Chamfer refuses an open edge run whose tool body meets a wall

**What was decided.** An open 2D Chamfer run is checked against the tool's
body above the chamfer's top plane. The body is the ideal cone from the
virtual tip (radius `height / tan(angle)`), limited to the tool's radius.
The body is swept along the complete ride (the lateral entry and exit
included) at heights above the top plane, and each sweep is intersected
with the model's section at that height. An overlap refuses the operation
by name, at the place of the overlap. The check is in the motion crate
(`machining2d::chamfer_body`), and the app dispatch gives it the tool's
radius and the heights to read (`ChamferBody::over`).

**Why.** The side read (`material_side`) probes the middle of each edge
only, at two heights below the top plane. It cannot see a wall at the end
of the run, and no check read the model above the top plane. The run
generated with no finding, and only the program gate saw the gouge. The
Prime Directive wants the refusal at generation, by name.

**Heights that are read.** Each facet is linear in Z between two vertex
heights. `ChamferBody::over` reads each such band above the top plane at
its two ends (0.01 mm inside) and at its middle. A prismatic model has few
bands. A model with more reads than 96 is read at 96 evenly spread
heights: a feature thinner than the gap between two reads can be missed
there. The program gate stays the second judge for that case.

**Considered and dropped.**

- *Stop the ride short of the wall, with a note.* The issue permits it.
  It needs a trim of the ride against a clearance set that changes with
  height, and new entry and exit moves at the trimmed ends. A wrong trim
  is a silent wrong cut. The refusal is the same answer that 2D Contour
  gives for an open run that ends at a wall (`clear_of_part`). A later
  issue can add the trim.
- *Call 2D Contour's `clear_of_part`.* It sweeps one radius at the cut
  levels. The chamfer tool is a cone: its radius changes with height, and
  the heights that matter are above the top plane, not at the cut levels.
- *Add the tool's radius to `ChamferParams`, or change the signature of
  `chamfer_open_runs`.* Each changes every caller and test that states the
  law on the face alone. A second door, `chamfer_open_runs_with_body`,
  keeps them unchanged. Only the app calls the second door.
- *Check the body below the top plane too.* There the cone is the chamfer
  itself: it overlaps the model by design. The end caps below the top
  plane stay inside the chamfer's own width, as on a closed loop's corner.
- *Use the shank and holder diameters.* The verify pass has laws for the
  shank and the holder (`ShankHit`, `HolderHit`). This check is for the
  cutting body only, up to the model's top.
- *Name the operation in the program gate's gouge line.* The issue asks
  for it also. The program simulation judges the final stock and keeps no
  record of which operation removed a cell. That is separate work in the
  simulation, filed as a follow-up issue (named in the PR body).

**Cost to change later.** The check is one module with one call site in
each ride branch of `chamfer_open.rs`. A trim in place of the refusal
replaces the two calls. Closed chamfer loops (`chamfer_with_tolerance`)
do not use the check: a closed loop has no run end, but a wall that stands
within the tool's reach of a loop is not read here either.
