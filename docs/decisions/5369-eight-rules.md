## #5369 - Eight process rules of 2026-12-03

**The order.** The maintainer read a table of eight proposed rules on
2026-12-03 and ordered: "write it". The coordinator gave the order to the
writer.

**What was decided.** Each rule has a bold name and one place:

| Rule | Place |
|---|---|
| **Audit order** | `docs/process/review.md`, under **Review audit** |
| **Audit marker** (`<!-- review-audit: <full head sha> -->`) | `docs/process/review.md`; the marker is in the fixed strings of `docs/process/issues.md` |
| **Runner fault re-run** | `docs/process/release.md`, under **Runner stops**; the runner check and the steps are in the `runners` skill |
| **Quick gate takeover** | `docs/process/merge.md`; merge loop condition 4 names it |
| **Waiting is idle** | `docs/process/roles.md` |
| **A hold stops new work only** | `docs/process/roles.md` |
| **Superseded post-merge runs** | `docs/process/merge.md`; the `runners` skill cites it |
| **Maintainer session duties** | `docs/process/roles.md` |

The `merge-ready` skill cites the three merger rules by name.

**Conflicts with existing rules: the stricter rule stays.**

- **A hold stops new work only** against the stop words of **Orders over
  coor**: a typed `HOLD` or `FREEZE` still stops the action that it names
  at once, also work in progress. The new rule covers the hold of an
  agent; it does not weaken a typed stop word.
- **Maintainer session duties** against the role table ("Main session ...
  Orchestrates nothing"): the idle reminder goes to the coordinator. The
  maintainer session picks no task and dispatches no agent. The next task
  of **Waiting is idle** comes from the coordinator.
- **Runner fault re-run** against **Runner stops** ("re-run one time"):
  the re-run on a different runner is that one re-run, not a second one.
  The **Red main hold** stays until a green run.
- **Superseded post-merge runs** against the **Post-merge hold**: a
  cancelled run is not green, and the run of the newest head is never
  cancelled.
- **Quick gate takeover**: the agent of a counted review of that head
  never runs the gate, so the review stays independent of the gate.

**Recommended options taken.**

- "Author not available" means no ACK to an `ORDER` after its one repeat
  (**Orders over coor**). No new time limit was made.
- The audit marker counts only from a collaborator, as the other markers.
- The re-run uses `gh run rerun`, so that its report updates the `main is
  red` issue. A `workflow_dispatch` with `ref` reports nothing to it.

**Dropped.** Each rule beyond the eight of the table.

**Cost to change later.** Text in four layers and two skills, and one
xtask pin (`the_rules_of_5369_keep_their_safeguards`).
