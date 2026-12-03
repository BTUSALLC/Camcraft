## #4095 - Klartext post: every iTNC 530 release from NC 340422 (step 3a)

**What was decided.** The Klartext post no longer checks for NC software
`340490-03` only. It accepts each iTNC 530 release that the HEIDENHAIN
dialect resolver knows, and the resolver flags decide the words:

- Cycle 200 on the `q395` level (60642x-04, profile `itnc-60642x-04`)
  writes `Q395=+0` after `Q211` (depth to the tool tip, the same meaning
  as the `q211` level, which has no Q395; iTNC 530 cycle manual for
  60642x-04; HEIDENHAIN Cycle Programming 670388-24, printed p74). Each other level is refused by name.
- Cycle 32 follows `g62Mode` and `g62TMaxUm`: NC 340422 writes
  `32.2 HSC-MODE` without option 2 (the resolver flag `g62Mode` is
  `yes` for it); `itnc-49x` and `itnc-60642x-04` need
  option 2 in the machine file for HSC-MODE and refuse a rough ask without
  it; T above 10 mm is refused on 340422 and 34049x-01..-04.
  Source: for 340422 the User's Manual 375 738-24 (printed p451-453)
  shows `CYCL DEF 32.2 HSC-MODE` in the cycle 32 example, but it heads
  the whole cycle "software option 2". No page of that manual says that
  340422 takes HSC-MODE without option 2. That part rests on the
  resolver flag and is unconfirmed by a manual page. For `itnc-49x` and
  `itnc-60642x-04`: 533 190-22 section 8.10, p509-511.
- Refused by name: NC 340420 (cycle 247 sets a datum value there, so
  `dialectCheck` refuses it), each release that the dialect table does not
  know, and each model other than iTNC 530 (TNC 640 is step 3b).

This supersedes item 5 of `5258-manual-change-verified.md` (the fixed
340490-03 check stays): the differences that it named are now resolver
flags that the post reads.

**Why.** The words of this post (TOOL CALL by number, M140 MB MAX, M137,
cycles 200/206/207/9/32/247, 4 decimals) are the same on all iTNC 530
releases from 340422, except the items above. The flags already carry
these items, so a fixed release check only refuses correct programs.

**Dropped.** Refuse 60642x-04 until a machine owner confirms it: dropped,
because the manual states the Q395 list and `Q395=+0` keeps the depth
meaning. A per-release golden for each release: dropped; one sweep test
pins byte-identical output for 34049x-01..-08 and 60642x-01..-03 against
the Picomax (34049x-03), and only the two releases with other words get
a golden (`itnc_340422_smoothing.nc`, `itnc_60642x_04_cycles.nc`).

**Cost to change later.** Low: a new flag value adds one branch in the
post and one golden. The missing-identity refusal text still names
"iTNC 530 NC 340490-03" as an example, to keep the 12 refusal goldens.
