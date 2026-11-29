## #4696 - Law (c) reads a straight move along its length

**What was decided.** Law (c) (shank and holder reach) and its overhang
backstop read a straight move at points along its XY length. The new module
`crates/sim/src/verify/reach_points.rs` gives the points.

- The spacing is `2 * sqrt(R * chord_tol)`, and never more than `R`. `R` is
  the narrowest disc that the law can use: the cutter radius or the narrowest
  band radius.
- Each point has its own Z on the move. The band bottom at a point is that Z
  plus the band offset.
- The last point is exactly `m.to`. The start of the move is not a point.
- A move that is not longer than one spacing gives its end point only. Its
  reading does not change.
- An arc keeps its chord joints (`law_points`), read at the Z of its end.
- One move has at most 2^20 points. A longer move uses a wider spacing.
- The test reference `reach_reference.rs` reads the same points, so the
  equivalence pins of #3588 compare the same law.

**Why.** The law read only `m.to` for a straight move. A shank that passed a
wall in the middle of a long move got no report (a `P1`: a collision that
passes). Points along the move give the same result as the same move in short
pieces, which the law always judged correctly. Discs of radius `R` at the
spacing `s` cover the swept band, less a strip `R - sqrt(R^2 - s^2 / 4)` at
its outer edge. The chosen spacing keeps that strip below `chord_tol / 2`.
The arc chords of the law already use the same tolerance.

The Z of each point is necessary for a ramp. A ramp that leaves a wall low
and ends high was clean at its end. A ramp that passes a wall high and ends
low must not get a false report from the Z of its end.

**Considered and dropped.**

- An exact swept test (the distance from a sample to the move segment). It
  needs the Z interval of the contact for a ramp, a second code path for a
  leaning band, and a swept form of `hidden_in_annulus`. The change is larger
  than a `P1` fix needs. It stays possible later behind `reach_points`.
- A larger disc radius at each point, to close the strip at the outer edge.
  It changes the verdict at the end point of each long move. It can add a
  report where the clearance is smaller than the tolerance. The strip is
  inside the tolerance that the arcs already have.
- The start of the move as a point. The start is the end of the move before,
  or the end of a rapid that the rapid laws judge. A point there can report
  one event two times.
- A fixed spacing (for example half the cutter radius). It leaves a strip of
  3 % of the radius, which is larger than the tolerance for a large tool.
- A change of the arc reading (the Z of a helix joint). It is a different
  defect and is not in this issue.

**Cost to change later.** The spacing rule is one function (`reach_step`).
The points are one function (`reach_points`). Law (c) and the reference call
them at one line each. A cost: on a ramp in a model-driven path, each point
has its own Z, so the overhang backstop slices one hidden plane for each
point while a band is below the stock top. A level move uses one cached
plane.
