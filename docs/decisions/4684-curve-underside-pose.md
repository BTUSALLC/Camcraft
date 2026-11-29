## #4684 - The curve 5-axis pass refuses down-facing poses and links through the part

Two rules close the defect class.

1. Pose rule. The curve pass reaches each chain from above: a vertical
   descent, a vertical rise and travel on the hop plane. A station whose
   tool axis points more than 1e-6 below the horizontal sits under a
   down-facing contact. The pass refuses it by drive curve and station
   number. A horizontal axis (a wall contact) stays legal.
2. Link audit. After the stream is built, each rapid and plunge is swept
   as the ball that it carries (the segment between the ball centres).
   The pass refuses the first link whose ball comes nearer than
   `r - band` to any facet. The distance is exact: a crossing test, then
   the endpoint and edge distances.

Dropped: skip the contact with a note. A skipped station leaves a gap in
a picked chain, and the user asked for the whole chain. Dropped: a new
approach that comes from below or from the side. That is a new link
strategy (effort:max) and needs a machine reach check. Dropped: a check
of the shank sweep on links. The pose rule keeps the shank above the
ball on each link, and the station shank check stays as it is.

To change this later, change the pose rule and the link audit together:
a pass that can approach from the side needs both.
