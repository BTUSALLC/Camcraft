## #5013 - the replayed posed axis takes the nearest letter branch

**What was decided.** The sim's letter reconstruction keeps the previous
frame's letters as the branch origin. For each new pose, `nearest_letters`
considers the canonical `(A, B)`, the same pair with B wrapped by 360, and
the other C=0 branch `(180 - A, B + 180)` with the same wraps. It picks the
candidate with the least letter travel. The first posed move keeps its
canonical values, because no branch is held yet. Only the timeline's replay
letters change. The verify verdicts, the traverse rates, `leg_frac` and the
linear path are untouched.

**Why.** `axis_to_angles` is a many-to-one inverse. Two poses that the
controller reaches on one branch can read opposite B values, and lerping
between those readings drives the replay through the long arc. The branch
choice makes the letters behave like the controller's addresses: shortest
turn, modal across rapids and re-entry.

**What was considered and dropped.** The brief suggested `(A + 180, B + 180)`
as the second branch. Under `cl::pose`'s composition that pair mirrors the
tool through the XZ plane (it flips the Y component); it does not rebuild the
same axis. The equivalent pair is `(180 - A, B + 180)`, confirmed against
`cl::angles_to_axis`. Rebuilding the axis from stream letters instead of from
the saved pose would change the replay law and the timing conventions; that
belongs to #4500, not to this fix.

**Cost to change later.** Small and local: `nearest_letters` and its call in
`script` are the whole change. A future replay that reads the controller's
own joint words can replace this reconstruction without touching the rest of
the timeline.
