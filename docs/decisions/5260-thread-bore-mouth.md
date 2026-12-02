## #5260 - Judge a coplanar mouth facet at the thread's major radius

On a verified round wall, allow a mouth facet in the entry plane when its
nearest point sits between the minor and major circles. The cutter still
answers to the major circle. A tessellator can put a facet in this annulus
without giving it a vertex on the minor rim.

Keep the minor-wall, floor and exit checks. A common allowance at every Z
would cover a shelf below the mouth or geometry above it. The interrupted
bore with a side slot needs separate proof. Its wall is not a round loop.
