## #5488 - One derived operation state for every surface

**Decided.** `crates/ui/src/operation_state.rs` derives one `OperationState`
(state word, move count, warning count, blocking count) from the world. The
Properties band and pill, the Browser pill and row, and the status line after
a generation read it. The post gate and the collision checks are not touched.

**Which count is right.** The count of all warnings of the cached toolpath
(93 on the seed). The Browser pill, the tree row and the status line already
counted that. The Properties band counted something else: the folded detail
lines, one per warning kind (plus entry and fixture lines), so it said 4. A
fold is a way to list the warnings, not a count of them. The band now says 93
too and keeps the folded lines as its detail list. The post refuses for the
92 of the 93 that stop the post (`Warning::blocks_post`; the one other is the
advisory `FluteShort`). The band says "92 of 93 warnings stop the post" as its
last detail line.

**State word.** A current toolpath with a post-blocking warning reads "Post
refused" (band, pill, Browser row "POST REFUSED", Browser pill "N post
refused"). Advisory warnings only: "Review". No warning: "OK" / "Up to date".
Blocked, stale and never keep their words. The old Properties pill ignored
warnings, so it said "Up to date" for a refused operation.

**Dropped.** Counting folded lines everywhere (hides the size of the problem;
the folded lines were never a count). A new warning severity enum (the
post's own `blocks_post` already is the severity).
