## #5322 - Keep the prior-stock reread within the reach law

**Decided:** The verifier rereads only the shank and holder warnings from
its reach law against the stock left by earlier operations. It appends
these results to the other laws' warnings afterward. The prior grid is
requested lazily when the reach law reports a shank or holder collision.

**Why:** The solid and undercut laws also emit `ShankHit`. A prior height
map cannot clear their collisions. In particular, a same-diameter shank
can meet an overhanging part while its holder stands above the prior
surface. A narrow undercut neck can likewise meet the roof. Both
convictions must remain.

**Considered and dropped:** Rereading the combined warning list loses the
origin of each collision. Filtering by `part` alone cannot distinguish
all laws. Disabling the reread for every model or undercut operation
would preserve safety but discard valid reach acquittals. Passing the
prior grid eagerly would compute it even when no reach warning needs it.

**Cost to change later:** A richer warning origin could replace the
isolated list. That change would touch warning producers, consumers and
pinning tests. The current change adds no dependency between crates.
