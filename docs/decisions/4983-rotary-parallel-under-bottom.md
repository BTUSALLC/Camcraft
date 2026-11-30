## #4983 - The Rotary Parallel Bottom test reads the real contact

**What was decided.** The generator is not changed. The test
`rotary_parallel_generates_radial_axes_and_verifies_clean` now holds each cut
to the Bottom by the model point nearest the ball centre
(`crates/app/tests/common/contact.rs`, a plain search of all the facets). The
bound reads each cut whose ball stands within one tolerance of the bar. The
test also asserts that 9 of each 10 cuts are read (all 1652 today), so the
bound cannot become empty.

**Why.** The test took the posed tip as the place where the ball touches the
bar. That is exact only on a truly round bar. The fixture is a 16-gon. PR
#4866 (#4686) changed half B to read the Bottom at the model point nearest the
ball centre. On a facet, that point is the foot of the facet's normal, not the
radial foot. The one move that the test refused has its centre at
(0.600, 5.243, -6.523). The ball touches the bar at z = -4.09995, at a distance
of 3.0000 (the ball radius). That is inside Bottom - tolerance (-4.1). Its
posed tip stands at z = -4.184. The move is on the 1-in-4 shoulder, where the
facet's normal also leans along the axis. The program is the one that #4686
decided. The test measured it with the old reading.

**Considered and dropped.**
- Put the radial reading back in `over_bottom`. This reverts #4686: a flat at
  the Bottom stays uncut again.
- Keep a cut only where the nearest point and the radial foot are both over
  the Bottom. The radial foot of a ball on a flat at the Bottom is under the
  Bottom, so this drops the passes of #4686 too.
- Drop a cut whose ball comes within one tolerance of a model point under the
  Bottom. The decision of #4686 already dropped this rule: it removes passes
  that the Bottom permits.
- Raise the tolerance of the old tip assertion only. That keeps a wrong
  reading and hides a touch under the Bottom of up to the new slack.
- Keep the tip assertion with a wider bound beside the contact bound. No one
  bound is correct for each surface: at an end face the tip can stand a full
  ball radius under the touch.
- A finer bar in the fixture. Other assertions of the suite read the 16-gon.

**Cost to change later.** One test and one helper file. If the maintainer
wants the radial reading on a coarse round bar, that is a change of
`over_bottom`, and this test is then read again against that rule.
