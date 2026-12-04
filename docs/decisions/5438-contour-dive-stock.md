## #5438 - 2D Contour reads setup stock footprint on `ContourParams` for plunge checks

**What was decided.** `ContourParams` gains `pub stock_footprint: Option<Region>`
(and `ContourParams::over_stock(xy)`), backed by `plunge_law::Solid::under`
over the tool disc (`tool_diameter * 0.5`). `OpParams::Contour` in
`generate.rs` populates `stock_footprint` with a conservative cover of the
stock when the tool is not centre-cutting. The cover is the convex hull of
every stock facet vertex in the generator's local XY frame, grown outward
by 0.01 mm. Without separate stock, it covers the material facets instead.
`geometry::stock_cover::footprint` builds the cover. The Contour caller
supplies the stock-frame conversion; the fallback material is already local.
An invalid input or transformed vertex, a degenerate hull, a geometry error,
an empty cover or an out-of-range cover vertex gives `None`. The plunge
check then treats the stock as unknown solid.
This cover is used for Contour only. In `machining2d`, `contour_step::graze`
(with `descent_dive::feed_down_over`), `contour_link::guard`, and
`contour_chain::plunge_open_chain` allow a non-centre-cutting dive when
`over_stock` proves the tool disc stays clear of the footprint, and still
refuse with `CENTER_CUT_REFUSAL` when the disc overlaps stock or no
footprint is given (`None` or empty).

**Why.** Without the setup's stock footprint, every wall-side, open-chain, and
keep-down dive treated all material outside the wall as unknown solid and
refused non-centre-cutting tools even when the lead-in started in open air
clear of the stock. Placing `stock_footprint` on `ContourParams` passes the
single stock model through all contour entry points (closed contours, open
chains, avoided, picked, whole-model, and finish bands) and keeps
unaccompanied direct tests fail-closed (`None` -> solid).

A sampled union of Z sections can omit a thin flange between its sample
planes. It cannot prove that a plunge passes through air. The convex cover
includes every facet at every height. Its outward margin accounts for the
region grid rounding. It can refuse a safe plunge into a cavity or beside concave
stock that the hull fills. This conservative refusal is preferable to an
unproved plunge through stock.

**Considered and dropped.**
- A sampled footprint, including one with more samples: any fixed sample
  count can miss a thin feature between the planes.
- The exact union of all projected triangles: it can preserve stock cavities,
  but needs more geometry work than the conservative cover for this fix.
- Changing the shared sampled projection for Face and posed operations:
  this review fix changes the Contour caller only.
- Duplicate `_with_stock` wrappers on the public contour functions (similar to
  adaptive roughing's `with_stock`): `ContourParams` already holds entry and
  approach parameters, whereas duplicating the nineteen `contour*` public
  entry points would widen the API for the same one field.
- Checking only `contour_step::graze`: `graze` calls `descent_dive::feed_down`,
  which calls `plunge_law::guard` unconditionally, and `contour_link::guard` /
  `contour_chain::plunge_open_chain` are separate axial-dive doors that must
  follow the same stock clearance rule.

**Cost to change later.** One public field on `ContourParams` and one helper
(`over_stock`) shared by the three plunge-guard doors in `machining2d`.
A tighter conservative stock cover can replace the hull without changing
those doors or the stored operation parameters.
