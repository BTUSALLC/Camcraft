## #4417 - G43.4 posts write the joint angles of the machine's tilt chain

**Decided.** The nest of `tilthead.mch` means "A carries B", as
`assets/machines/AGENTS.md` says ("the nest chain is the kinematics"). The
Fanuc and Doosan DNM posts no longer write the stream's pose letters as
they come. A prelude function, `chainAngles(p)` (`post::tilt_chain`), gives
the angles that the machine's A and B rotaries hold for the stream's tool
axis, for the nest order of the machine file. The machine check
(`machine::judge::pose_problems`) judges the same endpoint angles through
`machine::tilt_chain::joint_angles`. The post also checks cutting transitions
against the angles that its preceding blocks actually wrote.

The rule:

- No A rotary about X with a B rotary about Y, or a pose that turns at most
  one of the two: the letters are the joint angles (the two products are
  then the same rotation, so no program that turns one rotary changes).
- The outer factor of the tool-axis product is the parent rotary in a head
  chain, the rotary nearest the work in a table chain, and the table in a
  table-and-head machine. B outer: the letters. A outer: solved again.
- A outer: two solutions exist away from B = ±90 deg. Choose from the
  serialized pose (whole millidegrees) in both the check and the post.
  Prefer the principal solution (B in -90..90) if its signed, rounded
  output words fit both travels. Otherwise try the second solution.
  If neither fits, the principal solution gives the rotary and angle
  named in the refusal. Each word uses the axis's resolved sign
  convention from #4436.
- During a feed or arc on an A-outer chain, refuse an absolute joint
  change of half a turn or more, or a change of A when B reaches or
  crosses ±90 deg. A rapid can position on either reachable branch.
  This check guards against branch changes in a cut; it does not
  certify within-block pose interpolation or collision clearance.
- Doosan compares the signed, formatted A word to the last one
  written. If the word moves A, the post releases a clamped brake
  before that block, including when only the incoming B letter changed.

**Refused by name** (post and check):

- A and B both turn and the file does not state which rotary carries the
  other (a static mirror with no `parent` and no `turnsPart`).
- A rotary of the pair stated along -X or -Y turns: these posts write the
  angle unnegated.
- C turns as well on an A-outer chain: that pose is not solved.
- The post stops on an addressed G43.4 word outside rotary travel or on
  a discontinuous A-outer cutting transition. These errors prevent the
  standalone CLI from writing a partial NC file.

**Why.** The review of PR #4408 measured up to 27.3 deg between the
programmed tool axis and the axis that the machine reads, and a tool up to
0.37 mm into the model. A post must reproduce the CL axis or refuse.

**Dropped.**

- Refuse every pose that turns both A and B on an A-outer chain. Safe, but
  it refuses the shipped five-axis example on the shipped tilt head.
- Change the stream letters: the stream is machine-free and the sim and the
  dump read it. The joint angles belong to the machine.
- Change branches during a cut to keep both endpoints in travel. A feed
  rate cap slows the turn but does not correct the tool-axis sweep.
- Re-read the nest as "B carries A": the machine file and its AGENTS.md
  say the opposite.

**Cost to change.** The endpoint rule is in `machine/tilt_chain.rs` and
`post/tilt_chain.rs`. Both use the stream and output precision. The
post prelude also checks the transition from the held joint words.
