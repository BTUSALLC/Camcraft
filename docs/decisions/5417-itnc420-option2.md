## #5417 - DIN/ISO post: NC 340 420 writes G62 P01 only with software option 2

**What was decided.** The resolver profile `itnc-340420` gets
`g62Mode = option2` (it had `yes`). The DIN/ISO post `heidenhain.cps` thus
treats NC 340 420 as it treats 34049x: with option 2 in the machine's
`installed_options` it writes `G62 T.. P01 0|1 P02 0`; without option 2 it
writes `G62 T..` only, and a rough request gives the note "smoothing mode
rough is not written ... only with software option 2 (HSC machining)".

The profile `itnc-340422` inherits its flags from `itnc-340420`. So that this
PR does not change 340 422 by inheritance only, `ITNC_422` now states
`g62_mode: HscMode::Option2` itself. The line is the same text as in PR
#5408 (#4095 step 3a), which sets the same value from the 340 422 manual, so
the two PRs merge cleanly in each order.

**Why.** The User's Manual iTNC 530 NC 340 420, ID 360 994-23, lists the
finishing/roughing parameter and the tolerance for rotary axes of cycle 32
(G62) under software option 2 (front matter, page I), and its cycle 32
section (printed page 359) says that these input parameters are effective
only with the HSC filter (software option 2), otherwise the control shows
an error message. `yes` let the post write `P01` on a 340 420 without
option 2: a program that the control stops on.

**Considered and dropped.**
- Refuse each G62 on 340 420 without option 2: the tolerance T itself is
  not an option-2 parameter in that manual, and 34049x writes `G62 T..`
  in that case. The same behaviour keeps one rule for the iTNC 530.
- Leave `ITNC_422` to inherit the new value without its own line: same
  output, but a silent change of a second profile, and a merge conflict
  with #5408 on the next line.

**Cost to change later.** One flag in `heidenhain_profiles.rs` and the rows
of `g62_mode_and_t_range_boundaries`.
