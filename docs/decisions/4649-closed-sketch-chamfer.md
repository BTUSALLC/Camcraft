## #4649 - Closed sketch chains drive 2D Chamfer

**Decision:** A placed DXF profile, or closed chains selected from it, can
drive an upright 2D Chamfer on stock without a part model. Reuse the
existing sketch chain collector and resolved sketch plan, including the
placement and work-offset transforms. The operation's Inside or Outside
side applies to each selected chain; Auto reads nesting within each
profile, treating an outer loop as a boss and a hole as a bore.

The entire input is checked before any ride is generated. An open chain
refuses the operation by chain name, including a profile that also contains
closed chains. There is no partial generation of the closed subset.

**Why:** The existing sketch picker already owns chain identity,
placement and nesting. The existing closed chamfer generator already owns
the cone ride, tip offset, clearance checks and tolerance-bounded XY arc
fitting. Reusing those helpers keeps a straight-sided chain linear and
uses the same circular moves that model-edge chamfers verify and post.

The source door, selection memo and boundary preview use the same sketch
eligibility as generation. The new source does not add operation fields,
serialized project keys or crate dependencies.

**Safety boundary:** No collision, keep, gouge or stock check changes.
A drawn chain carries no permission to cut a kept part. A setup containing
a part or kept body continues through the existing verification and post
checks in full. Model-edge chamfers and open model-edge runs keep their
existing generation paths.

**Cache compatibility:** Advance the existing generator-output version
from 2 to 3. A profile chamfer had no successful generation under the old
rules, but the conservative existing version mechanism also prevents an
older stored path and verdict from being treated as current after this
change. Such caches read Stale and require regeneration; the project
schema remains unchanged.

**Dropped:** Open sketch chains, per-chain side or direction overrides,
new motion kernels and drawing-based part-cut allowances are outside this
change. Adding them here would enlarge the geometry and safety contract
beyond closed profiles on stock.

**Cost to change later:** Open sketch support must establish its material
side and preserve named refusals. Any change to kept-part checks needs
its own safety decision and negative pins. New serialized controls need
the normal project compatibility and stale-cache tests.
