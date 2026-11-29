## #2869 - Example case multiaxis/wrapped: a grooved bar on the A axis

**Decided.** The case `examples/catalog/multiaxis/wrapped` is a 20 mm x 20 mm
bar along X with one round-bottom ring groove at X0. Three operations use the
catalog ball mill `BN-0600`: Rotary Offset (rough), Rotary Parallel (finish)
and Rotary Contour (rings over the groove). The machine is the built-in
`Tormach 770MX + microARC 4`. A setup `Wrap` selects the `Tormach PathPilot`
post. The case test pins the three saved kinds and A motion in each posted
section. The full regenerate and rebuild checks are in the heavy lane.

**Why.**
- The rotary kinds refuse a model that is not a shape of revolution. A groove
  that wanders along X (a barrel cam) is refused with a message that names
  #2772. A ring groove is a shape of revolution, and it still shows A motion in
  each of the three kinds.
- Rotary Parallel finishes each free end face down to the A centreline. The
  flutes must reach the centreline from the stock radius. At radius 15 mm the
  8 mm shank of `BN-0600` touched the end face, and verification blocked the
  post. At radius 10 mm (stock radius 11 mm) the 15 mm flutes reach, and the
  catalog tool works without an edit.
- Without a setup, the post refused the program: "tilted move commands B -
  the machine states no B rotary". With a setup on the machine's own post,
  `Tormach PathPilot`, the program has A words only. #4422 tracks the
  refusal without a setup. The MCP surface
  selects a post only per setup (`set_setup_post`), so the script adds one
  setup.
- The rotary generators scale with the facet count. With 72 sectors and a
  0.5 mm axial step (4176 facets), Rotary Parallel took 56 s and Rotary
  Contour 18 s in release, past the 60 s case budget. A 30 mm bar with 48
  sectors (1632 facets) took 17 s alone, but 59 s beside the other heavy
  catalog cases. The final 20 mm bar with 36 sectors and a 1 mm step (1080
  facets) and a 0.2 mm finish tolerance takes about 14 s in the parallel heavy
  lane and about 30 s alone in debug.
- About 30 s alone in debug is too close to the 60 s budget beside the other
  cases of the debug suite. The `2d/slots` case (about 40 s alone) set the
  precedent: the two full checks move to the heavy lane, and a quick test
  pins the committed program.

- The rebuild is not the same on all hosts (#4604). Linux x86_64 and macOS
  arm64 each give the same program on each run, but 42 motion blocks differ
  in the last digit. The committed `wrapped.nc` is the Linux x86_64 output,
  the same host family as the cut runner. The quick test accepts the A word
  of its reference rapid from the two hosts, so it pins no single host. The
  exact `regenerates` and `rebuilds` tests and `cargo xtask catalog --check`
  stay red on arm64 until #4604 is fixed. Thus this PR merges after #4604.

- The recorded roughing pass does not keep the requested radial allowance
  (#4620). `Wrap rough` requests 0.3 mm, but its cutting tip radii are 9.992
  to 10.001 mm over a plain skin at radius 10 mm. It leaves about 0 mm
  radially. The README states this output and warns against a radial
  finishing allowance. The generator defect has its own P3 issue, #4620.
  This review fix changes the case notes and their pin, not the generator
  or the recorded program. The other README numbers were checked against
  the program, saved setup, tool, and original model generator.

**Dropped.**
- Stack this case on a generator fix for #4620 and regenerate the program:
  that would change the golden and need a separate output review. The
  requested correction can state the current result without that change.
- A golden for each host, or a new rebuild on each review host: the next
  host changes the golden back (pre-review of 947f8730d).
- A numeric tolerance in the exact NC comparison: the G93 inverse-time F
  words differ by up to about 20 units, so no small tolerance covers the
  difference, and a large one weakens the golden of each case.
- A known-fail marker on the heavy pair: the marker needs a test that fails
  on each host, and the pair passes on Linux x86_64.
- A sine (barrel-cam) groove: refused by the rotary kinds (#2772).
- A 30 mm x 50 mm bar: the project file was 17 MB, and the shank touched the end
  faces.
- A 20 mm x 30 mm bar: too slow beside the other heavy catalog cases.
- A tool edit (`flute_len` 20 mm, `shank_d` 6 mm): not needed at the smaller
  radius.

**Cost to change.** The project file is about 3.7 MB. Most of it is the Rotary
Parallel path: its raster samples each pass about every 1.1 mm, and it steps
the A rapids between passes. A coarser finish stepover did not make the path
smaller. A different part or kind changes only this case folder and its test.
