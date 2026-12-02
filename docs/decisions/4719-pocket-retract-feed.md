## #4719 - Fed vertical retract for 2D Pocket

**What was decided:** Add an optional `retract_feed: Option<f64>` (mm/min) on
`links::Approach`, scoped to 2D Pocket for this first slice. When set to a
finite positive value (at most `1e6` mm/min), every vertical lift out of a
cutting level feeds straight up at `retract_feed` to that level's existing
rapid-to-feed switch height (reading `feed_start` when stated, else
`min(mat_top + plunge_height, max(hop_z, mat_top))`), then rapids straight up
to the retract or clearance height. A lift whose target lies at or below the
switch height feeds for its entire length; a downward move or a lift starting
at or above the switch height remains rapid. `None` (default) preserves the
exact existing rapid vertical retract path and operation stamp digest.

**Why:** Storing `retract_feed` on `Approach` alongside `ramp_feed`,
`plunge_feed`, `predrilled`, and `feed_start` keeps the option where operators
and MCP callers already configure entry/link feeds, avoids touching every
non-pocket `OpParams` constructor, and prepares for widening to other 2D
operations without a wire-shape change. Tracking each level's `lift_mat_top`
before advancing `WalkState::above` ensures level-to-level lifts use the
switch height of the level being left rather than the next level below it.
Gating `.camproj` saves on conditional `RETRACT_FEED_PROJECT_VERSION = 91`
(while keeping `PROJECT_VERSION = 88` when `retract_feed` is `None`) ensures
older CamCraft builds refuse files with an explicit retract feed instead of
silently reverting to rapid retracts, while leaving all ordinary saves
unchanged and avoiding version collisions with open PRs using v89 and v90.

**What was considered and dropped:**
- Adding a top-level field on `OpParams::Pocket` (rejected: duplicates the
  `Approach` feed vocabulary and would force a second migration when other 2D
  kinds adopt fed vertical retracts).
- Encoding "unset" as `0.0` (rejected: `Option<f64>` distinguishes unset rapid
  from an invalid explicit `0.0` feed rate, omits the key naturally in JSON,
  and resets cleanly via `null` in MCP patches).
- Stepping unconditional `PROJECT_VERSION` (rejected: breaks compatibility for
  unrelated documents that never set a retract feed).

**Cost to change later:** Widening `retract_feed` to other 2D `Links` kinds is
a small follow-up: relax `retract_feed_elsewhere` and `generation_links`, wire
the kind's lift call sites through `fed_retract::lift_approach`, and expose
the existing UI row on those kinds. Folding `RETRACT_FEED_PROJECT_VERSION`
into the unconditional ladder later is a one-constant removal once
`PROJECT_VERSION` steps past 91.
