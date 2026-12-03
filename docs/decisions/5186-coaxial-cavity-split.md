## #5186 - Coaxial bores split by an enclosed cavity are separate holes

**What was decided:**

- Hole recognition splits a chain of touching coaxial walls at each wall
  that is wider than a wall on each side of it. A straight tool enters
  from one end and passes no wall narrower than the walls before it, so
  no tool reaches such a wall from either end. It is an enclosed cavity,
  not a counterbore. The cavity wall is dropped. The runs on the two
  sides become separate holes.
- A counterbore at either end of a chain stays in its run. A stepped
  hole (a counterbore over a through hole, or a back counterbore that is
  open at the bottom) still folds into one stepped hole.
- An end that opens into a cavity is never a mouth. The run is blind at
  that end (`through: false`). In the reported can, the top hole is entry
  Z100, floor Z90, blind, not stepped. The bottom bore is a reverse
  record that enters from Z0. Top-side tools do not use it.
- A wall with floor evidence at both ends is a sealed void and no hole.
- The same split applies to the radial (X and Y) records.

**Why:** The #2601 rule folded any coaxial walls whose spans touch. A
wide cavity wall touches the bores of both plates, so the fold bridged
the cavity. The result was one stepped hole across 70 mm of air: Thread
refused a counterbore that does not exist, and Drill computed a depth
through both plates.

**Considered and dropped:**

- Mark the top hole `through`. The Drill then adds the breakthrough
  allowance and the drill point length below the cavity ceiling. The
  hole record cannot carry the depth of the cavity, and the drill point
  length grows without limit as the tip angle gets smaller. In a short
  cavity over a narrower far bore, the drill could cut the far plate.
  Blind is the safe record. A user who wants a clean breakthrough sets
  the Drill depth.
- Test air with a point-in-solid ray between the bores. The radius
  order of the walls already gives the answer without a second mesh
  query.

**Cost to change later:** Low. The rule is one function
(`crates/motion/src/drilling/chain.rs`). A record field for the cavity
depth would let a later change mark such holes `through` with a safe
breakthrough limit.
