## #5438 - 2D Contour reads setup stock footprint on `ContourParams` for plunge checks

**What was decided.** `ContourParams` gains `pub stock_footprint: Option<Region>`
(and `ContourParams::over_stock(xy)`), backed by `plunge_law::Solid::under`
over the tool disc (`tool_diameter * 0.5`). `OpParams::Contour` in
`generate.rs` populates `stock_footprint` with a conservative cover of the
stock when the tool is not centre-cutting. The cover is the convex hull of
every stock facet vertex in the generator's local XY frame, grown outward
by its mesh error allowance plus a 0.01 mm rounding margin. Without declared
setup stock, no cover is available. The part alone does not prove where the
raw stock ends. When the operation's source is the declared stock itself,
its material facets supply the cover.
For any other operation source, missing stock facets supply no cover.
`geometry::stock_cover::footprint` builds the cover. The Contour caller
supplies the stock-frame conversion; stock-source material is already local.
An invalid input or transformed vertex, a degenerate hull, a geometry error,
an empty cover or an out-of-range cover vertex gives `None`. The plunge
check then treats the stock as unknown solid.

`operation::contour_stock` collects the allowance with the declared stock
into the generation job. `stock_cover::mesh_chord_error` supplies the
parametric mesh bound. A box
has no mesh error. A cylinder uses `r * (1 - cos(PI / CYLINDER_SEGMENTS))`,
the largest gap between the true round and an inscribed mesh chord.
A stock copied from a model uses its known mesh fidelity and recorded chord,
or the importer's chord cap at full fidelity. Unknown fidelity supplies no
cover. A carried enclosing box (#319) keeps the larger of the mesh
allowances of the declared stock and of the incoming setup's stock, because
the box encloses their meshes only; an unknown bound on either side supplies
no cover (dropped: zero allowance for the carried box, which let a dive pass
between a mesh chord and the true round). Missing declared
stock still supplies no cover. Rigid frame changes preserve the error bound;
its XY projection cannot increase the bound.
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
includes every facet at every height. Its outward margin accounts for mesh
chord error and region grid rounding. It can refuse a safe plunge into a cavity or beside concave
stock that the hull fills. This conservative refusal is preferable to an
unproved plunge through stock.

The second review found two gaps in the first conservative cover. An
undeclared plate can extend past the part's outline. A round stock mesh also
stands inside the true bar between its vertices. The maintainer required
both gaps to be closed before a new safety review. The earlier part fallback
and fixed rounding margin alone are therefore replaced by the choices above.

**Regression pins.** `without_declared_stock_outside_boss_still_refuses`
checks both plunge and arc entry without declared stock.
`true_cylinder_rim_between_mesh_chords_refuses_non_centre_cutting_dive`
checks the app's refusal near the true rim of a D300 bar.
`cylinder_cover_contains_true_rim_between_mesh_chords_in_rotated_frame`
checks the cover after translation and rotation.
`missing_or_invalid_mesh_allowance_cannot_prove_air_clearance` checks the
conservative result when the allowance is absent or invalid.
`unknown_stock_fidelity_cannot_prove_outside_lead_clearance` checks that
unknown fidelity on a stock copy cannot prove an air plunge.
`declared_stock_as_operation_source_keeps_air_entry` checks the permitted
material fallback when the operation's source is the declared stock.
`carried_rotated_cylinder_keeps_mesh_chord_allowance` and
`carried_incoming_rotated_cylinder_keeps_its_mesh_chord_allowance` check the
refusal in a carried setup, for a yawed D300 bar as the declared stock and as
the incoming stock.

**Considered and dropped.**
- A sampled footprint, including one with more samples: any fixed sample
  count can miss a thin feature between the planes.
- The part outline when no stock is declared: it cannot bound the raw stock.
- A fixed 0.01 mm margin alone: it cannot cover the chord error of a large
  round stock. Its error grows with the stock radius.
- Guessing an analytic shape from its facets: the declared stock and fidelity
  records already provide the required error bound.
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
