## #5152 - One PR fixes the three red cut-gate release-lane steps

**What was decided.** One PR, branch `issue/5152-gate-fix`, fixes the three red release-lane steps of cut gate run 46705559391 (release branch 0681d2bb8):

- The two `#[ignore]`d producer tests in `crates/app/tests/contour_dxf_sketch/closed_chamfer_cache.rs` are converted to the early-return pattern used by `crates/app/tests/part_off_saved_before_3452.rs` (L145-147): `if std::env::var_os("<ENV>").is_none() { return; }`. The two tests drop their `#[ignore]` attribute and their opt-in `assert!`; the `#[test]` attribute, the env opt-in variable (`RECORD_PRE_4649_C274` / `CHECK_PRE_4649_C274`) and every producer line are unchanged. The release lane therefore runs them (fast no-ops) instead of panicking on the opt-in assert.
- The six stale fig8 goldens are re-recorded with `WRITE_GOLDEN=1` from the worktree, through the generator tests that write them (`planner_switch`, `shared_planner`, `kernel_baseline`). No golden is hand-edited. No generator is touched.

**Why.** The release lane runs `--ignored` with no env opt-ins set. The c274 tests asserted the opt-in at line 91 and line 115, so both panicked in the release lane (contour_dxf_sketch FAIL). The six goldens were last re-recorded by `307323f10` ("test(sync): re-record the old-planner baselines that main changed") before the convex-shadow fix, and the fix commit `7bff0cea0` re-recorded only the four goldens it moved (#4732), leaving these six stale (offset_pass_start and pocket_pass_start FAIL). The stale goldens are recorded data, not source; re-recording them is the fix the issue sanctions.

**Dropped.**
- A third golden class. The c274 structure change (test-only) carries no golden change, per the maintainer's word.
- A generator fix. The paths keep their levels and cut length and move by 0.011 mm at most (7bff0cea0); the stale goldens match no generator bug. A generator change would not be this issue's fix.
- Keeping `#[ignore]` on the two c274 tests. That leaves the release lane red; the early-return pattern fixes the lane and is the repo pattern for producer tests.

**Recorded paths that moved.** All six goldens were last touched by `307323f10` (offset) or `78ea9051a` (zigzag) and are byte-stale since the convex-shadow fix. The commit that moved the reading is the generator change behind the four-golden re-record: `7dc6212ce` ("fix(geometry): a sliver facet shadow no longer refuses the model section") builds each facet shadow as a convex loop on the 1 nm grid, and `7bff0cea0` ("test(app): record again the four fig8 goldens that the convex shadow moves") re-recorded the four goldens that moved (`kernel_pocket2d_fig8_waterline_auto.cl` 2697→2502, `offset2d_fig8_auto.cl` 4623→4638, `offset2d_fig8_outside.cl` 4623→4638, `offset2d_fig8_outside_arc.cl` 4590→4605), leaving these six stale. None of the six was touched by `7bff0cea0` (verified with `git log --follow`).

Old reading → new reading (header line `; HSMW-CL vN scale=0.001mm moves=N`):

| Golden | Old | New | Δ | Sibling evidence in 7bff0cea0 |
|---|---|---|---|---|
| `offset2d_fig8_inside.cl` | 3642 | 3645 | +3 | auto/outside: 4623→4638 (+15) |
| `offset2d_fig8_inside_arc.cl` | 3642 | 3645 | +3 | outside_arc: 4590→4605 (+15) |
| `kernel_pocket2d_fig8_waterline_inside.cl` | 3027 | 3015 | -12 | waterline_auto: 2697→2502 (-195) |
| `kernel_pocket2d_fig8_waterline_outside.cl` | 6375 | 6300 | -75 | (sibling 2502, unchanged) |
| `kernel_pocket2d_fig8_rings_outside.cl` | 7635 | 7560 | -75 | (sibling 2502, unchanged) |
| `kernel_pocket2d_fig8_zigzag.cl` | 8979 | 8844 | -135 | (sibling 2502, unchanged) |

The offset pair increases by 3 moves each. The sibling offset goldens recorded by `7bff0cea0` increased by 15 moves each (4623→4638, 4590→4605) with the same procedure and the same commit; the increase is the drift shape for the offset goldens, not a regression. The four pocket goldens decrease by 12, 75, 75 and 135 moves, in the shape documented for fig8 pockets in the issue's #5099 evidence. `kernel_pocket2d_fig8_waterline_auto.cl` re-records byte-identically (2502 → 2502), as do `offset2d_fig8_auto.cl`, `offset2d_fig8_outside.cl` and `offset2d_fig8_outside_arc.cl` (4638, 4638, 4605): the re-record procedure reproduces main's current goldens where they are current, and only the six stale files change.

The #5099 evidence (paulsvc, verbatim): "The generated CL has `moves=2502`. The recorded golden has `moves=2508`." and "Commit `7bff0cea0` ('test(app): record again the four fig8 goldens that the convex shadow moves') recorded it for the convex-shadow fix: sliver facet shadows were clockwise on the 1 nm grid, so `Region::union_all` read them as negative material. The paths keep their levels and cut length and move by 0.011 mm at most."

**Limits.** The re-records cover the four `--release -- --ignored` generator tests (`planner_switch`, `shared_planner`, `kernel_baseline`). The light twin `fig8_pocket_kernel_baseline_light` (Waterline Auto) re-records byte-identically (its golden `kernel_pocket2d_fig8_waterline_auto.cl` is unchanged). This PR does not re-record the four sibling goldens; it only verifies they are byte-identical under the re-record procedure. It does not touch `fig8.camproj` or any private file, and it does not re-record any golden other than the six named.

**Cost to change later.** The goldens are data files; a future intended output change re-records them with the same procedure. Re-verifying the six stale-golden diffs against the four recorded siblings is one `git diff --stat` per sibling plus `git log --follow`.
