## #4984 - Rotary Parallel Bottom pin reads the facet sag

**What was decided.** The test `rotary_parallel_generates_radial_axes_and_verifies_clean`
now allows the posed tip to stand one facet sag, `r * (1 - cos(pi / 16))`
(0.115 mm for the radius 6 bar), under the Bottom bound of 0.1 mm.

**Why.** #4866 (#4686) holds half B to the Bottom by the model point nearest
the ball centre. The test measured the posed tip instead. The axis is radial,
not the normal of the 16-sided facet, so the tip can stand under that contact.
The failing move has a tip at z -4.184, and its contact on the facet is at
about z -3.95. This is over the Bottom. The verify verdict of the test is clean.

**Dropped.**
- A change of the generator. The contact reading is correct and has its own
  pins in `halves_tests.rs`.
- A nearest-point helper in the test. The helper is not public, and a copy
  would add about 40 lines to a file that is already large.
- A bound only for half B. The half A cuts stay inside the tighter limit
  today, but the one shared loop keeps the test simple.
