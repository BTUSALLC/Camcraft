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
- A notch narrower than the tool is never entered. The law gives the centre
  a little room in the air past the mouth, so 2D and 3D cut the mouth from
  outside and leave the rest of the notch. Before #5185 the 2D op refused.
  The test pins the new result: no gouge, and the centre stays past the
  mouth and a radius off the ends of the side walls.

**Why.** One open-edge law for 2D and 3D picks gives one result for the
same notch. The maintainer named the #5185 law as the law of record. The
3D growth adds only air: the level law still sections the model at every
plane.

**What was dropped.**

- The `open_pick.rs` strip law of the first version (see above).
- The first version's change of `open_side::open_footprint` to also read a
  selection source. After #5184 a picked 3D Pocket never reaches that law
  (`source_built` is false), so the change had no effect.
- A refusal by name of a notch narrower than the tool. The #5185 law cuts
  what the tool can reach from the air past the mouth; a refusal would need
  a second rule on top of that law.

**Cost to change later.** The pass is `OPEN_PASS_PER_R` in
`open_edge.rs`, for 2D and 3D. The 3D call is one match in the 3D Pocket
arm of `generate.rs`; the floor Z comes from `finish_picks::Limit`.
