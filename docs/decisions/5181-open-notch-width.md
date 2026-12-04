## #5181 - An open notch is cut past its open edge, 2D and 3D Pocket

**What was decided.** (Rework of PR #5293 on the order of the maintainer
session, coor seq 9457, 2026-12-03: "rework #5293 to main's open-edge law
(#5296: centre passes the open end by half the radius)".)

- 2D Pocket: this PR adds no law of its own. The open-edge law of #5185
  (`operation/open_edge.rs`, PR #5296) already grows a picked 2D floor past
  its open edges by 1.5 r plus the stock to leave, so the centre passes an
  open edge by half a radius. That law cuts the 3.5 mm notch of the issue
  with the 3 mm tool. The first version of this PR had a second law
  (`operation/open_pick.rs`, a strip of r plus the leave on each open edge).
  It is removed: the two laws together grew the mouth twice, and the centre
  then passed the open edge by more than a radius.
- 3D Pocket with picked faces: #5184 (PR #5289) keeps the region to the
  footprint of the picked faces. For the notch floor that footprint ends at
  the mouth, so the per-level erosion shut the mouth and the op was refused.
  The same #5185 law now grows that footprint past its open edges
  (`open_edge::past_open_picks`). The blocked area is the part material, and
  the material of the setup's other parts, standing above the lowest Z of
  the picks. The law stands down where the Boundary settings are edited and
  on a tilted frame, as the 2D law does.
- A notch narrower than the tool is refused by name, in 2D and 3D Pocket
  (second rework, on the maintainer's decision on PR #5293 and two
  reviews: rest material in an open notch narrower than the tool must not
  be silent). Without a rule, the open-edge law gave the centre a little
  room in the air past the mouth, so both ops cut the mouth from outside,
  left the rest of the notch, and said nothing (`warnings=[]`, only two
  entry notes). Now one rule, `open_edge::refuse_narrow_notch`, runs
  wherever either law grows a picked floor past an open edge: the cutter
  with the stock to leave sweeps the grown floor opened by `r + leave`;
  floor left outside that sweep and deeper than half of `r + leave` past
  it is a notch the cutter cannot enter, and the op is refused. The
  refusal gives the notch's width (bisection on the floor's erosion, said
  to 0.1 mm), the tool's diameter and the uncut area, and says what to do
  (a smaller tool, or leave the notch out of the selection). This meets
  the "Done means" of #5181 as written. The test helper keeps the path's
  notes, and the test asserts the named refusal for both Pocket and
  Pocket3D.

**Why.** One open-edge law for 2D and 3D picks gives one result for the
same notch. The maintainer named the #5185 law as the law of record. The
3D growth adds only air: the level law still sections the model at every
plane.

**What was dropped.**

- The `open_pick.rs` strip law of the first version (see above).
- The first version's change of `open_side::open_footprint` to also read a
  selection source. After #5184 a picked 3D Pocket never reaches that law
  (`source_built` is false), so the change had no effect.
- The first rework's result for a notch narrower than the tool (cut the
  mouth from the air, leave the rest with no word): silent rest material,
  refused by the maintainer.
- Reporting the uncut notch in a note or an incomplete mark, with the
  mouth still cut. A refusal is what #5181's "Done means" names, and it
  makes the user choose the tool; a note on a path that looks done is easy
  to miss.
- A rule on all rest material of every picked pocket. A round cutter
  leaves a cusp in each inside corner (0.41 of `r` from the sweep in a 90
  degree corner), which no pocket reports; the half-radius depth keeps
  those cusps out. Rest in a closed pocket (no open edge, so no growth)
  is not changed here; the rule runs only where the open-edge growth can
  turn an unenterable floor into a mouth-only path.

**Cost to change later.** The pass is `OPEN_PASS_PER_R` in
`open_edge.rs`, for 2D and 3D. The 3D call is one match in the 3D Pocket
arm of `generate.rs`; the floor Z comes from `finish_picks::Limit`. The
narrow-notch depth is `REST_DEPTH_PER_R` in `open_edge.rs`; a sharp inside
corner (under about 84 degrees) of an open picked floor leaves a cusp
deeper than it and is refused too. A change to a note instead of a
refusal is one call site in each law.

### Rework 3: a short notch narrower than the tool (PR #5293 audit)

**Chosen.** The audit of worker-2 on head `abebc2a23` found that a 2.8 x
1.6 (or 1.45) mm notch with the 3 mm tool was cut with no word: its rest
(0.66 or 0.51 mm on the centre line) is shallower than `REST_DEPTH_PER_R`.
The main session set `needs-rework`: each case that leaves rest in a
narrow notch is refused or reported. Now a piece of shallow rest is also
refused by name when the picked boundary inside it turns inward by
`NOTCH_TURN` (135 degrees) or more in sum (`notch_ends`). The two walls
and the end of a notch turn 180 degrees, whatever the shape of the end.
One inside corner that the depth law passes (84 degrees or wider) turns
96 degrees at most, so its cusp stays unreported, as before. Pin:
`a_short_open_notch_narrower_than_the_tool_is_refused_by_name` (2D and
3D, both depths); mutation `notch_ends` returns `None` makes it red.

**Why.** Depth alone cannot tell a notch's end from a corner's cusp: the
1.45 mm notch leaves 0.34 r, less than the 0.41 r of a 90 degree corner.
The turn of the boundary inside the rest piece tells them apart and does
not depend on the chords of a round end.

**Dropped.** A lower `REST_DEPTH_PER_R` (it would refuse every 90 degree
inside corner of an open picked floor). A note instead of a refusal (the
same reason as above). A rest-area limit (it depends on the tool size and
the notch shape).

**Cost to change later.** `NOTCH_TURN` and `VERTEX_NEAR` in
`open_edge.rs`; one call in `refuse_narrow_notch`.
