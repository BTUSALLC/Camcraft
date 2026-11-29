# #4200 - STEP import speed: no doomed mesh attempts

## #4200 - STEP import speed: no doomed mesh attempts

**What was decided.** Two changes, both keeping every verdict the same:

1. `crates/geometry/src/step.rs::read()` starts at the looser chord the
   file's edge gaps allow, when `EdgeGap::loose_chord_mm` says the fine
   chord is ruled out. Before, the importer meshed the fine pass first,
   waited for the refusal, and only then retried at the same looser chord
   the gaps already implied.
2. `crates/kernel/src/mesh_deviation.rs` gained `measure_probe`: a
   `measure_within` sweep that stops as soon as a certified bound makes the
   exact final acceptance expression `bound + SNAP_MOVE_MM > tol_mm` true.
   `machining_mesh::planned()` uses it only on a pass that can still replan
   finer. The tolerance and the snap are passed through; the stop test uses
   the same expression as the caller's `judged` check (#4632). A
   pre-subtracted `tol_mm - SNAP_MOVE_MM` cutoff was dropped: it is not
   equivalent in floating point and could stop the probe while `judged` was
   still exactly the tolerance, handing out a partial report. The replan
   branch needs only the boolean "the judged deviation is past the
   tolerance", not the exact figure. The finer pass and the refusal
   branch still measure in full, so every handed-out figure and every
   refusal text is what the full sweep gives.

**Why.** The rotor file (#4200) spent 547 s of its budget on a pass that
could only be refused: a 234 s plan at the fine chord, then a ~126 s
deviation sweep of that doomed plan (the measured before figure in the
PR #4632 readings table). The edge gaps of the file rule out
the fine chord before a single triangle is planned; the law (#2976)
already retries at the looser chord after the refusal. The deviation
sweeps are 88-95 M samples, about 15 per triangle; the replan decision
does not need their exact figure.

**Considered and dropped.**
- Raising the 300 s import watchdog: the maintainer's bound, not ours to
  move.
- Speeding the sweep itself (position-only NURBS evaluation, per-face
  parallelism): neither keeps the golden figures byte-identical
  (shared refine budget makes results order-dependent; the pinned
  solidcore evaluator gives no bitwise-safe position-only path).
- Probing the last pass (replan impossible): the refusal text would
  report a partial figure; the pinning tests hold the full one.
- Probing `mesh_redivide`'s per-face measure: it needs the exact bound
  to choose its candidates.

**Cost to change later.** `measure_probe` is one extra entry point on
`measure_inner`; dropping it returns `planned()` to one line. The
pre-emptive loose start in `step.rs` is six lines before the tries loop;
the refusal-driven retry stays as it was.
