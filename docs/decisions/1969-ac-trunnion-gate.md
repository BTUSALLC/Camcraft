## #1969 - The machine program gate on an AC trunnion with no RTCP

**What was decided.**

- On a machine whose control states `rtcp: false` and whose
  work-turning rotaries nest as one chain (C riding on A), `machine::
  check_ops` judges each operation on the post's own solution of its
  path (`app::machine::trunnion_stroke`), not on the tool axis's
  canonical `[A, B, 0]` letters. Those letters name a B that this
  machine does not have, so a lean toward X was refused as "states no
  B axis" although the trunnion reaches it with C and A.
- The solution is `ChainMachine::solve` (`camcraft_post::kinematics::
  chain`), the one solve the #1973 track also reads: a simultaneous
  section as the non-RTCP AC trunnion pass builds and solves it, from
  the entry `fixture::chain_posting` carries in program order; any other
  section solved fresh, as the 3+2 post stands it.
- A path the solver refuses (an A outside its travel at every turn of C,
  an axis the cradle cannot reach) is refused with the solver's reason
  and the path move it stops at, when the solver names one.
- A simultaneous section posts the solved X, Y and Z, so each solved
  pose is judged against the X, Y and Z travel in program coordinates,
  as the pass's own `within_travel` reads them, with the same wording.
  The tip's travel check is left out for it. A section posted fresh
  keeps the tip's travel check: the 3+2 post writes the tip in its
  tilted work plane.
- A simultaneous section whose work offset is not at the world origin
  is refused by name (`fixture::off_origin`, from #1973): the pass
  solves the record's world X, Y and Z, so the solve here cannot be
  matched to what it posts. The post was already blocked for it by the
  fixed-steel check; the machine check now says it too, instead of
  passing it clear.
- `MachineCheck::check_path_with` takes `Judged { travel, pose }`: what
  the caller judged on the posted motion. `check_path` keeps its
  signature (`travel` is the lathe stroke's flag, `pose` false), so the
  NC-file check and `camcraft-sim check` are unchanged.
- Every other machine keeps the canonical letters and the tip's travel,
  word for word: a controller-RTCP head (tilthead.mch), a 4th axis,
  3 axes, and two rotaries that do not nest.

**Why.** The gate must judge what is posted. The pass already refuses
an A outside its travel and a solved pose outside the linear travel;
the gate now says the same before the post, by name, and passes what
the pass posts.

**Rotary speeds.** The issue asks for rotary speed ceilings. The pass
fits each simultaneous move's inverse-time feed to the stated axis
speeds (`AxisSpeedLimits`, G93), so the posted motion never asks an
axis for more than it states, and a rapid's rate is the machine's own.
There is nothing for the gate to refuse that the post would post, so
no rotary speed refusal is added. The linear feed ceiling stays as it
was.

**Tests.** `crates/app/tests/machine/ac_trunnion_gate.rs`, over the
invented trunnion of `ac_trunnion_swing`: a lean the trunnion reaches
passes and posts through a script that opts into the pass (the program
carries the solved A and an inverse-time feed); an A outside its travel
is named and blocks the post; a pivot swing past a linear stroke is
named where every tip is inside; a 3+2 section is judged on the solved
A and C. All four fail with the judge left out (the canonical "states no
B axis", and no stroke refusal).

**Not done.** A controller-RTCP AC machine still reads the canonical
letters (out of this issue's scope). No shipped post opts into the pass
yet, so the posting test uses its own script.
