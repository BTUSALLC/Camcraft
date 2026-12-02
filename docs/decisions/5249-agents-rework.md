## #5249 - AGENTS.md: merging, review and labels for several accounts

**What was decided.** `AGENTS.md` is the hybrid of two drafts: variant B (a
restructure of "Pull Request Law" into "Open and update", "Labels", "Review
law", "Merge law", "Conflicts and refresh", and a new section "Who acts") with
four sentences of variant A and the fixes of an independent comparison. Trust
follows the evidence and the role, never the model. The rule name **Review
tier** stays (two skills cite it); it is now the evidence standard.

**Why.** On 2026-12-02 there were 419 label events in one day, six merges
during a red main, eight merges in two minutes with a breaking PR among them,
and repeated review rounds on one head. The file did not say who owns a label,
what a merger must check, or how to tell two agents of one account apart.

**The maintainer's five answers** (relayed by the coordinator session on
2026-12-02; the main session confirms them on the PR before it merges):

1. A PR under the safety floor can merge on its safety floor evidence from
   each model. A PR that fixes a `P1` issue still needs the maintainer's word.
2. A batch is at most four PRs. Then the merger waits for the green
   post-merge run.
3. An ASK does not set `needs-maintainer`.
4. Only a `Maintainer:` line from the account `NeoTech` is his word. A plain
   label removal is not.
5. A `feat` PR merges when it is reviewed, not at the cut, unless the
   maintainer must decide. A breaking PR stays at the cut (the conservative
   reading: his answer named `feat` only).

**Rules that get looser** (accepted; each needs the maintainer's word on the
PR):

| # | Rule | Consequence |
|---|---|---|
| L1 | A review from each model counts if it shows the evidence | A small or local model can give the review that lets a PR merge. |
| L2 | The safety floor has no model floor | A G-code, collision, simulation or geometry PR can merge on a review from each model, if the review shows a named mutation, the catalog suites and the other rows; the evidence is self-reported. |
| L3 | The reviews of the second session and of pool jobs count | They post counted reviews with a marker, without an approval for each model. |
| L4 | A different agent of the author's account can give the independent review | The proof is the `Agent:` line, the author id in the PR body and the review slot at the broker. |
| L5 | Class MECHANICAL keeps `merge-ready` | After a refresh with a hand edit in `Cargo.lock`, `CHANGELOG.md` and the like, the PR gets no new review; the merger reads that diff. |
| L6 | Class DELTA gets a delta review only | After a conflict resolved by hand, only the conflict lines get a review. |
| L7 | One review for each head | A second collaborator cannot start a full review of a head that has a counted review; a defect still goes in as a change request. |
| L8 | Orders over coor | A typed order from the maintainer session, the coordinator, an admin session or a named peer on the same machine is followed, inside the existing rules. |
| L9 | Reviews from before the `Agent:` rule keep their count | Old reviews without the line count, also on a PR of the same account. |
| L14 | A `feat` PR merges when it is reviewed (answer 5) | A new feature can get to `main` between cuts; a cut ships what is on `main`. |

**Considered and dropped.**

- L10: a quoted maintainer word lifts the red main hold (variant A). Any
  account can write a quote. Dropped.
- L11: an agent that quotes the maintainer removes `needs-maintainer`
  (variant A). Dropped: only the account `NeoTech` removes it, with the
  `Maintainer:` line.
- L12: `.md`-only PRs outside the batch limit (variant B). Dropped: xtask
  tests read `AGENTS.md` and skill files, so such a PR can turn main red.
- L13: only four senders can stop an agent. Dropped: a `HOLD` or `FREEZE`
  from each verified sender stops the action.
- The model in the `Agent:` line (variant A). Dropped: it puts the model back
  into each record.
- The "Model" column of the role table. Replaced by one cost hint sentence:
  a cheaper Claude model for the smaller effort is a cost choice, never a
  trust rule.

**Standing orders that now have a home in the file** (from
`start-orchestrator`): before and after screenshots in a UI PR; no build of
a PR branch for the maintainer unless he asks; **Take over** after 24 hours;
the 90-minute claim on a `P1` or `P2` issue.

**Cost to change later.** The skills and agent files of the follow-up issue
cite these rules. A change of a rule name or of the `Agent:` line format
needs a search in `.claude/` and `xtask/`. The broker does not enforce the
red main hold, the batch limit or the post-merge hold; the merger does.
