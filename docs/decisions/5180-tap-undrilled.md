## #5180 - Drill kind: a tap into a hole that is not drilled is refused at generate

**What was decided.** A Drill operation whose cycle taps (`Tap`,
`FloatingTap`, or `Auto` with a tap) reads each hole it enters inside the
thread's basic minor diameter (ISO 68-1: D1 = D - 1.082532 P, from the
tap's diameter and pitch), from the top down to the tap's lowest point
(`operation/tap_entry.rs`). The raw stock is read first: a hole the stock
already has is open. Only where the raw stock stands in the way is the
stock that the setup's earlier operations leave read (the prior grid of
#992, revolved for a lathe's axial hole). A hole still not open is refused
by name, with its position, the height that stands in the way and the
minor diameter to drill. Nothing cut ahead, or a program ahead that
cannot be read, counts as not open. The Drill kind already digests the
program ahead in its stamp, so a reorder marks the tap Stale.

**Why.** A tap cuts only the thread form. Fed into solid stock it breaks.
The Drill kind with the tap cycle generated, verified clean and posted a
`G84` over an undrilled hole. #992 closed the same gap for thread mills.

**Dropped.**
- Reading the part model as material: the stock is what stands in the
  tap's way, and for a stock-source operation the "material" is the stock
  itself. A tap that enters the part is judged by the part's own laws, as
  before.
- Judging taps on a stock turned off the machine axes through a
  part-source operation: the column sim cannot read the program ahead
  there, so such a tap is refused, as #992 refuses a thread mill. A
  stock-source operation reads it in the stock's own frame and is judged.
- A tolerance class: the facets are read 0.05 mm inside the minor circle
  (a hole modelled in flats stands a sagitta inside its circle); a 6H
  minor diameter's tolerance is several times wider.

**Cost to change later.** Small: one function, called once in the Drill
arm of `operation/generate.rs`.
