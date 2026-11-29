## #4611 - Label the 3D, rotary and 5-axis finish value Cusp height

**What was decided.** The visible label of the surface-finish value is
"Cusp height" on the 3D Finish, 5-axis (Contour5D, Parallel5D, Flow5D,
MultiAxisContour, RotaryFlow, Swarf and the shared swarf editor) and Rotary
pages, including Rotary Flow. The label stays "Tolerance" on 2D Contour,
2D Chamfer, Bore, drilling/holes, probe, wire and turning pages. Each renamed
row gets a short hint: "surface finish: the highest ridge left between
adjacent passes, by the scallop law". Hints that named the old label now name
the cusp height. The project key `tolerance`, every parameter name, MCP
schema and serialized data stay unchanged.

**Why.** In these kinds the number is the maximum cusp height that the
scallop law leaves between adjacent passes. A reader who sees "Tolerance"
expects the chord-fit error of a 2D contour and cannot see the finish
control. In 2D, chord tolerance is the correct trade term, so that word is
kept there.

**What was considered and dropped.** Renaming the stored key or the
parameter name was dropped: it would change project files and MCP schemas
for a wording fix. Renaming the 2D, hole, probe, wire and turning labels was
dropped: their values are real chord or verify tolerances.

**Cost to change later.** Low. The labels and hints are UI strings in six
files; the pinning tests are `every_field_lives_on_exactly_one_section` and
`rotary_flow_page::the_flow_passes_tab_draws_the_axis_group_the_band_rows_and_the_guide_hint`.
