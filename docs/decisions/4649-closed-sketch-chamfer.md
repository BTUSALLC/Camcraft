## #4649 - Closed sketch chains drive 2D Chamfer

**Decision:** A placed DXF profile, or closed chains selected from it, can
drive an upright 2D Chamfer on stock without a part model. Reuse the
existing sketch chain collector and resolved sketch plan, including the
placement and work-offset transforms. Inside and Outside apply to each
selected chain. Auto reads nesting within each profile: an outer loop is
a boss and a hole is a bore.

The entire input is checked before any ride is generated. An open chain
refuses the operation by chain name, including a profile that also contains
closed chains. There is no partial generation of the closed subset.

**Why:** The existing sketch picker owns chain identity, placement and
nesting. The existing closed chamfer generator owns the cone ride, tip
offset, clearance checks and tolerance-bounded XY arc fitting. Reusing
those helpers keeps straight-sided chains linear and uses the same
circular moves that model-edge chamfers verify and post.

Natural Auto chains use the existing whole-region generation when they
belong to one profile, every nesting parent is selected, and their climb
directions agree. Reuse the existing natural-group helper so the
whole-region offset checks can see interactions between neighboring loops.

Explicit sides and selections that cannot group keep their per-chain
meaning. Existing region offset, difference and intersection operations
identify overlapping neighboring offset ride bands and refuse them by
chain name. The existing per-chain offset topology checks still apply.
These source-planning checks do not change a motion kernel.

**Boundary compatibility:** Keep the existing 2D Chamfer refusal of
edited Boundary settings. Its cone lies on the picked wall, so the ride
cannot be offset or clipped. The same command door applies to model and
sketch sources before planning; Boundary-based omission or clipping is
not added. Select the intended closed chains instead.

The source door, selection memo and boundary preview use the same sketch
eligibility as generation. No operation fields, serialized project keys
or crate dependencies are added.

**Safety boundary:** A drawn chain carries no permission to cut a kept
part. The initial implementation missed the program simulation credit gate:
a cached sketch chamfer could excuse its bevel over a sharp part added
after generation. The live post recheck already refused that cut by name.
The shared sketch-chamfer predicate now removes its edge-break credit at
the same central gate as stock-source chamfers. Whole profiles, picked
chains and layers, including unresolved typed sketch picks, are judged
against the sharp kept model. Program simulation, render and setup-sheet
simulation use that gate. Existing generation and live post solid checks
are unchanged. This only tightens sketch chamfer simulation; model-edge
chamfers and deburr keep their existing credit and generation paths.

**Cache compatibility:** Keep the generator-output version and stamp
terms unchanged. The base cannot generate a successful sketch chamfer,
so it cannot hold an older valid path for this new source. Save and
reopen retain the new path and geometry. The existing input-based stale
mechanism continues to invalidate a cache when its inputs change; there
is no project schema change or unrelated cache churn.

**Dropped:** Open sketch chains, per-chain side or direction controls,
new motion kernels and drawing-based part-cut allowances are outside
this change.

**Cost to change later:** Open sketch support must establish its material
side and preserve named refusals. Any change to kept-part checks needs
its own safety decision and negative pins. New serialized controls need
the normal project compatibility and stale-cache tests.
