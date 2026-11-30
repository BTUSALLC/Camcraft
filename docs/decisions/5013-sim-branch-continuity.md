## #5013 - the replayed posed axis takes the nearest letter branch

**What was decided.** The branch choice is ONE shared function,
`cl::pose::nearest_letters(canonical, held)` (moved out of `sim::script`,
where the first round had it private). It considers the canonical
`(A, B)`, the same pair with either letter wrapped by 360, and the other
C=0 branch `(180 - A, B + 180)` with the same wraps, and picks the
candidate with the least letter travel from `held`. `None` (no branch in
play - before the first stated pose) keeps the canonical values, and a
canonical pair with a non-finite letter passes through unchanged.

Every consumer of the letters calls it, each threading its walk the way
the replay does (the first stated pose keeps canonical, a later one
resolves against the held letters):

- `sim::script` (the replay timeline) - as in the first round.
- `verify::sweep::mid_turn_sweeps` (law c3), through its new
  `held_letters` walk - for a single path these are the replay's own seg
  letters, home start included.
- `verify::midpose` - new `letter_poses`, and `intervals`/`turn_intervals`
  now take letters instead of axes; every interval consumer reads them
  (`avoid`, `contact`, `solid`, `posed_steel`, `mesh_steel`/`mesh_posed`,
  `rapids`, `rapids_posed`, `rapids_radial`).
- `verify::rotary::rotary_hits` (the posed-steel radial field law).
- `stock_sim::field_rotary::rotary_chords_law` (the rotary stock chords).
- `post::dump` - the record's commanded A/B/C letters (and the explicit
  return-to-upright zeros) resolve the same way, so the NC carries the
  chosen branch: a machine turns the shortest path between COMMANDED
  letters.

Same-branch programs keep every letter bit for bit: canonical wins ties
(strict `<`), so output moves only where a near-pole flip or an
equivalent-pair wrap actually happens.

**Why.** `axis_to_angles` is a many-to-one inverse. Two poses that the
controller reaches on one branch can read opposite B values, and lerping
between those readings drives the tool through the long arc. The first
round changed the replay only, which left the verdict laws and the posted
NC judging and commanding a motion nobody drew - the review's blocker.
The letters the replay turns, the letters the laws lerp and the letters
the NC commands are now one choice, made in one place.

**What was considered and dropped.** The brief suggested `(A + 180, B + 180)`
as the second branch. Under `cl::pose`'s composition that pair mirrors the
tool through the XZ plane (it flips the Y component); it does not rebuild the
same axis. The equivalent pair is `(180 - A, B + 180)`, confirmed against
`cl::angles_to_axis`. Dropping the "first posed move keeps canonical" guard
(resolving the first stated pose against home) was considered and kept out:
it would move first-lean posted letters in programs whose first pose sits
far from home, against the byte-identical regression bar. The cross-
operation carry of held letters into a path's first turn stays as it was
(per-path verdicts and per-section posts start fresh; the replay timeline
alone spans operations) - that is pre-existing and belongs to #4500's
scope. Rebuilding the axis from stream letters instead of from
the saved pose would change the replay law and the timing conventions; that
belongs to #4500, not to this fix.

**Cost to change later.** Small and local: `nearest_letters` in
`cl::pose` and its calls are the whole change. A future replay that reads
the controller's own joint words can replace this reconstruction without
touching the rest of the timeline.
