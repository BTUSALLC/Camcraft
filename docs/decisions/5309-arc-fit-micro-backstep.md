## #5309 - Tolerate sub-lattice micro-backsteps in 2D arc fitting

**What was decided.** Extract chord-sweep verification from `crates/motion/src/machining2d/arcs.rs` into `arc_sweep::checked_sweep` (`crates/motion/src/machining2d/arc_sweep.rs`) with `ARC_MICRO_BACKSTEP = 5e-6` mm (5 units of `geo2d::SCALE = 1e6`), capped by `tol * 1e-2` and enforced against cumulative retreat behind the furthest forward sweep angle reached (`peak`). Re-record `crates/app/tests/golden/kernel_pocket2d_fig8_waterline_auto.cl` with `WRITE_GOLDEN=1` through `fig8_pocket_kernel_baseline_light`. No golden is hand-edited.

**Why.** `arcs::arc_over` wrapped every chord angle step through `step.rem_euclid(2.0 * PI)`. Any negative step — including `-1.41e-8` rad from a 1 nm (`1e-6` mm) Clipper2 integer-lattice backward jog on `fig8.step`'s waist arc (`(-43.442831, 100.264762) -> (-43.442830, 100.264762)` on macOS arm64) — wrapped to `~2 * PI` and failed the sagitta bound, splitting one arc into `[Arc, zero-length Feed, Arc]` and adding +2 duplicate `ShankHit` warnings. On `main` (`b029e6a6c`), `kernel_pocket2d_fig8_waterline_auto.cl` already contained 354 such `Arc -> zero-Feed -> Arc` splits and 792 zero-length `Feed` moves. Accepting sub-lattice backsteps up to `min(5e-6, tol * 1e-2)` mm (200x under the 1 um CL lattice, 2,000x under `ARC_FIT_TOL`, and verified byte-identical up to `2e-5` mm on `fig8`) removes the discontinuity at `step = 0`, eliminates all 354 broken arc splits, and matches `offset2d_fig8_auto.cl`'s waist arc (`Arc -44746 105985 I-20867 J108403 S-1`) across platforms.

**Dropped.**
- Stripping collinear quad-diagonal vertices in `crates/geometry/src/geometry/slice.rs`: touches a shared crate (forces the 869-step batch gate), moves all three `kernel_laws_fig8` pinned tables (`2D Offset`, `2D Adaptive`, `3D Pocket`) and sibling goldens, and still leaves `arcs::arc_over` discontinuous on 1 nm backward jogs produced by `Region::offset`. The separate pre-existing macOS arm64 waist `Feed` divergence in the heavy-only `waterline_outside`, `rings_outside`, and `zigzag` cases is filed as #5356.
- Calling `ring_fill::clean_walk` inside `waterscan.rs` only: fixes waterline pocketing alone and leaves `fit_arcs` and `fit_arcs_sided` brittle for every other caller.
- Relaxing CL golden comparison: masks real toolpath changes instead of making the generator deterministic.

**Recorded paths that moved.**

| Golden | Old moves | New moves | Δ | Geometry and safety check |
|---|---|---|---|---|
| `kernel_pocket2d_fig8_waterline_auto.cl` | 2502 | 648 | -1854 | `arcs` 648 -> 237; `feeds` 1770 -> 327; zero-length feeds 792 -> 24; `Arc -> zero-Feed -> Arc` splits 354 -> 0; `rapids` 63 and `plunges` 21 unchanged; Z-levels `[12.0, 2.0, 1.5]` unchanged; cut length `11994.7120 -> 11994.7762` mm (`+0.0642` mm); max XY deviation `0.0075` mm (`< ARC_FIT_TOL = 0.01` mm); zero `Gouge`, zero `Crossing`; notes (`1`) and `FluteShort` (`1`) unchanged; `ShankHit` `147 part:true + 23 part:false -> 27 part:true` (split island chords collapsed into single arcs where any part hit reports `part: true`) |

Sibling goldens verified byte-identical under the fix: all five `offset2d_fig8_*.cl` goldens (`fig8_offset_rings_unchanged_by_the_shared_planner`), `kernel_pocket2d_fig8_waterline_inside.cl`, all 14 other light twins (`xtask gate light`, including `kernel_laws_fig8`), and every non-ignored golden in `camcraft-motion` and `camcraft-app` (`example_catalog*`, `golden_cl`, `solid_law_goldens`). On `m3`, `waterline_outside`, `rings_outside`, and `zigzag` outputs are byte-identical before and after `arc_sweep`.

**Limits.** Only `kernel_pocket2d_fig8_waterline_auto.cl` is re-recorded. No private files (`testdata/models/fig8.camproj`, `testdata/models/testpart.sc`) or unrelated goldens are touched.

**Cost to change later.** One constant (`ARC_MICRO_BACKSTEP` in `crates/motion/src/machining2d/arc_sweep.rs`) and one golden re-record with `WRITE_GOLDEN=1`.
