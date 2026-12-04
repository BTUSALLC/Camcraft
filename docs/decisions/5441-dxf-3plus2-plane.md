## #5441 - A DXF profile in a 3+2 setup lies on the setup's own top plane

**What was decided.** When the stock of a setup is copied from a model
and turned off upright (the 3+2 part alignment carries it,
`align_stock::following_stock`), `sketch::stock_face` places profiles on
the setup's top plane: the highest Z of the turned stock, flat in the
setup frame. The XY origin and the turn about Z are those of the stock
before the setup's alignment (`inverse(alignment) ∘ stock pose`), so the
alignment does not move the profile. A model stock whose tilt the
alignment does not explain is refused with `NO_TOP_FACE`. A stock with
no finite top is refused with the new `NO_STOCK_TOP` (it read "no stock"
before). An upright stock, and each plain 3-axis setup, keeps its
placement.

**Why.** Before, the face frame composed the turned stock pose with the
old local top Z, so the profile stood on the side plane at the old top's
height (`origin [0, 25, 25]`, the -90 turn), and the contour path drops
that turn. The module law says "a setup's part alignment does not move
it"; taking the XY origin from the stock before the alignment keeps that
law, and the drawing keeps its XY against the setup datum.

**Considered and dropped.**
- The XY of the turned stock origin: it moves with the turn (Y -25 in the
  reproduction), so a line drawn at Y 0 lands at the edge of the stock.
- Placing a tilted model stock with no alignment at its world top: the
  in-plane origin is then a guess. It is refused by name instead, as a
  tilted box or laid cylinder already is.

**Cost to change later.** One function, `sketch::turned_model_face`;
the pinning tests are in `crates/app/tests/sketch_3plus2.rs`.
