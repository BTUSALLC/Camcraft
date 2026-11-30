## #4755 - Crease and Geodesic keep the programmed depth window exactly

**Decided.** The resting tests of the crease pair (`crease::rests`, used
by Corner and Pencil) and of Geodesic (`geodesic::resting`) keep the tip
inside `[bottom_z, top_z]` to the float skin `TOUCH_EPS` (1e-7) only. The
rule is one pair of helpers in `finishing3d/params.rs` (`below_floor`,
`above_ceiling`). A center whose tip leaves the window does not rest, so
the pass has no point there: the pass is cut short, not moved.

**Why.** The raster's `support_at` already keeps the floor at
`TOUCH_EPS`, and the pencil header says nothing cuts below `bottom_z`.
The tolerance is the currency of the surface fit (how near a facet may
come to the ball). It is not slack on a depth that the user programmed.
Before the fix, a crease or a pad up to `tolerance` under Bottom was cut.

**Dropped.**
- Clamp the tip up to `bottom_z`. The clamped center no longer touches the
  surface, so the point is not a resting reading. The raster also refuses
  such a point; it does not clamp it.
- Fix only the floor. The crease pair had no ceiling check at all, which
  is the same defect class (the window is broken). The fix adds the
  ceiling to `crease::rests` too, and the PR also closes #4973.

**Cost to change later.** One constant in two helpers.
