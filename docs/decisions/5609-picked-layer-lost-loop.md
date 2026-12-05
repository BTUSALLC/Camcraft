## #5609 - A layer picked for a pocket never loses a loop without a word

Decisions taken without the maintainer:

- **Refuse, do not repair.** The chainer lists what it cannot chain
  (`SketchChains::rejected`) and repairs nothing. A 2D Pocket, Adaptive2D or
  Offset2D on a picked layer now refuses by name when the chainer rejected
  geometry on that layer. Before, the pocket was built on the chains that
  were left. With two loops of one layer on a shared edge the layer had no
  chain, and the pocket cleared the island. Trace and Engrave already refuse
  in this way (`sketch_mark`, #1869). The text is the same, with what to do.
- **A repeat is let through.** `DuplicatePrimitive` and `DuplicateChain`
  name geometry whose first copy is kept, so no loop is lost. A pocket on a
  layer with a line drawn twice generates as before. Dropped: a refusal of
  each rejected primitive, as Trace has. It would refuse drawings that
  pocket correctly today.
- **The other layer was not the cause.** The report says that a loop of a
  different, unpicked layer on the edge of the island removes the island.
  On main that drawing chains all three loops, and the pocket is correct. A
  test pins it with the third layer absent, present, and moved 0.1 mm. The
  loop is lost when the second loop is on the island's own layer: the shared
  edge is a branch, and the chainer rejects both loops.
- **Not changed: 2D Contour.** A contour on a picked layer still cuts the
  chains that are left. It leaves a loop uncut. It does not cut into one. A
  refusal there is a different change.
- **Cost to change later.** Low: one function in `area_sketch.rs`. No
  document format and no toolpath changes.
