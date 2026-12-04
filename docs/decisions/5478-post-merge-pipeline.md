## #5478 - Post-merge hold becomes a parallel pipeline

**The order.** The maintainer gave the order on 2026-12-04, on #681: the
merger merges the next PR while an earlier post-merge run is in progress,
when a post-merge runner is free, so the runners test in parallel. A red
run stops all merges. The red main hold stays.

**What was decided.**

- **Post-merge hold** is a free-runner check, not a wait for the current
  head of `main` to be green. Before each merge on `main`, inside a batch
  and between batches, the merger reads `gh run list --workflow
  post-merge.yml --limit 20`. A runner is free when the count of runs in
  `queued` or `in_progress` is lower than the count of online self-hosted
  runners with the label `camcraft-post-merge`. When that read fails, the
  count is 2. No merge when no runner is free. No agent cancels a run.
- A run whose `conclusion` is `failure` is a red main. It names the
  `headSha` of that run, not the newest head of `main`. The report script
  still skips a commit older than the last reported one, so a later green
  can close the rolling issue while an older red run is unreported. The
  merger reads the run list. That close does not lift the hold.
- The green post-merge run of the named fix commit closes the issue. A
  green run of a commit that does not contain the fix does not. After the
  fix merges, `main` stays closed until the run of that fix commit is
  green. The fix does not wait for a free runner.
- The `PROCESS_VERSION` PR of a batch still does not count in the four,
  and it does not wait for a free runner.
- A cancelled run is not green, is not a red main, and does not hold a
  runner. The hold reads each post-merge run.
- **Maintainer bulk merge** lifts the free-runner check before the bulk
  and between its merges. It does not lift a red run. After the sweep, the
  next merge follows the new hold. The runs of the bulk test in parallel,
  one run for each merge commit.
- **Merge batches are small** stays at most four. A safety-floor PR and a
  breaking PR each still merge alone. Each merge of the batch now waits
  for a free runner. That wait is stricter than the old rule, which let
  the merges inside one batch follow with no wait.
- The manual hold of the queue is set when no runner is free, or when a
  run is red. It is not set only because one run is in progress while
  another runner is free.
- The workflow file is unchanged. It already starts one run for each
  commit, does not cancel a run, and lets runs finish out of order.

**Dropped.**

- A wait until the current head of `main` is green before the next merge
  or the next batch: dropped. The order is to merge when a runner is free.
- A merge with no runner check: dropped. That queues runs and does not
  match "when a runner is free".
- A change to `.github/workflows/post-merge.yml`: dropped. The parallelism
  is already there. The process rule was what serialized the merger. A
  `.github/` change is the maintainer's merge.

**Not loosened.** The red main hold. The batch cap of four. A safety PR
merges alone. A breaking PR merges alone. **Post-merge cancel**. The fix
of a red main does not wait, and `main` stays closed until that fix run is
green. A side branch still uses the local batch gate after a sync. The
free-runner wait inside a batch is stricter, not a loosen.

**Cost to change later.** The rule **Post-merge hold** in
`docs/process/merge.md`, the sentences that cite it in **Red main hold**,
**Merge batches are small**, **Post-merge cancel** and **Maintainer bulk
merge**, the `merge-ready` skill, one sentence in the coordinator, the
oversight tick in `docs/process/roles.md`, and one paragraph in the
`runners` skill.
