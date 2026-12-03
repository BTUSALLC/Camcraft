## #3331 - Turning start and exit points, slice 3: the blade kinds

**Decided.** Groove Rough and Groove Finish take a start and an exit pick.
The capability is `PickCapability::Meridian`, as for the nose kinds. Each
arm calls a new law, `turning::with_blade_picks`
(`crates/motion/src/turning/start_exit_blade.rs`), after its kernel. The
law reads:

- Groove Rough: the blade width, its `stock_to_leave`, the kind's tolerance.
- Groove Finish: the blade width, no stock to leave, the kind's tolerance.

The blade law has these tests, each refused by name:

- The pick is in air: outside the bar radius, or past the free end of the
  bar by half the blade width.
- The rapid to and from the pick does not cross that bar.
- The feed between the pick and the cut is tested as a band: all stations
  that the blade covers on the move, grown by half the width on each side.
  The part in that band, with the stock to leave, stays under the tip.
  Thus the two side faces of the blade are tested against the groove walls.
- That feed comes down onto the cut (and leaves it) along the length of
  the blade: the pick stands outward of the cut by a climb of about 6
  degrees or more. The blade is not dragged sideways along a floor.

**Why.** The nose law of slice 1 tests one circle at the middle of the tool.
A blade has a width, so a slanted move can take a side face through a
groove wall while the middle stays clear. The band test is the same boxcar
reading that the groove verdict uses (`revolve::span_max`), so the pick law
and the verdict agree. The shared `Bar` of slice 1 gets one constructor
(`Bar::grown`) with the growth in radius and in station given apart, and
its refusal names the growth.

**Dropped.**

- A pick on a blade path with an arc: refused by name. The band test
  reads straight moves only.
- Moving a bad pick to the nearest legal place: refused instead, as each
  pick law does.
- Part, Form Turning and Boring Turning keep the "owed" row (`PICK_OWED`).
  Part has the parting law; Form Turning has a form profile; Boring Turning
  approaches from inside the bore. Each needs its own law (later slices).

**Cost to change.** Small. Each arm has one call; the capability is one
row in `KindInfo::pick`; the law is one file.
