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

Before grouping or generating a ride, the selection is checked as
singleton sampled regions with the existing intersection, difference and
inward-offset operations. The rule deliberately follows the geometry the
planner samples. It is not an exact relation classifier for the original
curves and does not claim to find every overlap.

Let `e(A)` be the largest chord error of any segment of chain A after
sampling. Lines contribute zero. For a circular segment of radius `R`,
absolute sweep `a` radians and its actual step count `n`, use the stable
formula `e = 2 R sin²(a / (4 n))`. A circle has `a = 2 pi`. Use the real
step count from the existing sampler, including its cap, rather than the
requested sagitta. A rigid translation or turn of the profile or upright
work offset preserves this distance. The implementation adds a floating
arithmetic pad: with `k = 64 * f64::EPSILON` and
`M = max_abs_local_XY_bound + max_abs_pose_XYZ + 1`, each placed chain
uses `b = e * (1+k) + k*M`. The pair allowance is
`E = b(A) + b(B) + grid allowance`. This accounts for coordinate scale;
it is not an exact-conditioning proof at arbitrary floating magnitudes.

The sampler requests `s = (valid_tolerance * 0.05).clamp(1e-4, 5e-4)`.
For each arc or circle it sets `q = min(s/R, 0.5)`, takes an angular step
`h = 2 acos(1-q)` when `q > 1e-12` and `pi/4` otherwise, and computes
`n = clamp(ceil(a / max(h, 1e-4)), minimum_steps, 1024)`.
The minimum is 4 for an arc and 24 for a circle. Consequently the
requested 0.0005 mm sagitta is not a global error bound: at 1,024 steps a
full circle has error `2 R sin²(pi/2048)`, approximately `R * 4.70619e-6`.
That exceeds 0.0005 mm above approximately R106.243, and 0.0001 mm above
approximately R21.249. At tolerance 0.01, R4 has 199 steps and error
0.00049844192937 mm; R200 has 1,024 steps and error
0.00094123808477 mm. The two chain errors add.

The fixed-point region grid has a 0.000001 mm quantum. Rounding one input
point moves it by at most `sqrt(2)/2` grid units. The depth budget is
0.000016 mm: it covers both input roundings, integer intersection
truncation, offset point roundings and cleanup, plus round-join flattening
and tiny endpoint suppression. The identified quantization propagation
is `6 sqrt(2)` grid units; add two grid units of depth for the one-grid
round-join flattening and less than 0.4 grid units for endpoint suppression,
then round the total up to 16 grid units. This grid budget is deliberately
separate from the operation's full tolerance. Before the negligible
ordinary-coordinate arithmetic terms, two
R4 circles at tolerance 0.01 have E 0.00101288385874 mm; two R200 circles
have E 0.00189847616953 mm.

A partial overlap requires area outside both singleton regions and a
nonempty intersection after a round inward offset by `E/2`. The intended
sampled overlap depth is twice the largest inscribed radius of the
intersection; the offset evaluates it within the numerical budget above.
This is not the same as testing area,
and E is not a promised bound on which analytic intersections are found:
replacing each curve by its chords can already hide a small lens. The
same allowance handles a false sampled overlap at a real shared curve.
Straight-edge slivers have no curve allowance; a 0.0001 mm rectangular
overlap must still refuse.

Use the existing Clipper round-offset operation through
`Region::offset_with_arc_tolerance`, a thin parameterized wrapper with
0.000001 mm arc flattening tolerance for this guard. Ordinary
`Region::offset` retains its existing 0.005 mm setting and output. The
smaller tolerance is necessary because that default exceeds this guard's
error budget. A sharp/mitered erosion is unsuitable: at re-entrant
corners it can remove more than a Euclidean erosion and hide a deeper
overlap. No offset engine or alternate geometry representation is added.

Identical distinct chains are refused as duplicate passes. A contained
chain must leave one shell with one hole when subtracted; shared
boundaries are refused, including a strip that splits the outer region
into two shells. Both chains are named. The rule applies to all sides
and tip offsets. Separate, strictly nested and boundary-only touching
regions remain eligible for the existing checks. The side of an explicit
selection still applies independently to each chain. Existing nonzero
tip-offset ride-band clearance checks are unchanged.

Eligibility to generate does not promise permission to post. A turned
T-junction or two chains sharing a curved edge can generate both rides
and still receive the existing `Crossing` finding on their combined
motion. That finding continues to hold normal posting. Do not weaken the
crossing law or suppress its warning to make a touching-selection control
post. The control checks generation and retains that separate post hold;
tangent-circle and known tiny-overlap controls also require a clean post.

**Known limit:** Two R4 circles centred at X = -3.99995 and +3.99995
overlap analytically by 0.0001 mm. Their 199-point samples can instead
have a 0.000398442 mm gap. This selection generates and posts under the
sampled-region contract, as does the exact tangent control at X = -4
and +4. It is retained as an explicit known-limit pin, not described as
an overlap the check catches. No new analytic geometry engine or blanket
refusal of curved contacts is added.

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
