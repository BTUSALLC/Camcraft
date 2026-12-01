## #4585 - Shared holding tabs for plasma, laser and waterjet

**What was decided**

1. **One tab engine in `motion::sheet`.** `waterjet/tabs.rs` moved to
   `sheet/tabs.rs` without a change of behaviour. `sheet/tabs_auto.rs` is
   new. `waterjet::JetTabs` is now a name for `sheet::tabs::SheetTabs`.
   The laser profile rides the waterjet generator, so it gets each new
   field with no laser code.
2. **Automatic tabs by count or by spacing.** A count lays that many tabs
   on a contour. A spacing lays `ceil(ring length / spacing)` tabs. The
   tabs are spread evenly by arc length on the kerf ring. The first ideal
   place is the middle of the longest segment of the ring.
3. **Corner avoidance is a slide inside the tab's own share of the ring.**
   A sharp corner is a vertex of the part contour that turns the cut by
   30 degrees or more. A gap stays its half width plus one kerf width away
   from each sharp corner, and clear of each manual tab. A tab moves from
   its ideal place only inside its own share (pitch / 2 less the gap). So
   two automatic tabs never meet. A tab that finds no place is refused by
   name. It is never laid on a corner.
4. **Automatic tabs go on outer contours only.** A hole takes automatic
   tabs only through an override.
5. **A per-contour override is a point.** The closed contour nearest
   `near` takes its own automatic tabs, or none. This is the same way a
   manual tab finds its contour. Two overrides on one contour are refused.
6. **Plasma: one torch span for each stretch.** A tabbed plasma contour is
   cut as the stretches between its gaps. The torch goes out at each tab.
   Each stretch has straight leads, as the waterjet stretches have. The
   stretches are cut in the order of travel, so each hop crosses one tab.
7. **The torch record permits one repeat of a contour id.**
   `cl::PlasmaCut::is_sane` accepted each contour id one time. It now
   accepts the next stretch of a tabbed contour: the span immediately
   before has the same id, role and parent, the role is not `Open`, and
   neither span is a small hole. Each other repeat is refused as before.
   The `.cl` text and the project file keep their format.
8. **The plasma laws read a tabbed contour as one cut that is not free.**
   `sim::verify::plasma` joins the consecutive spans of one id into one
   cut with `tabbed: true`. Its path goes through each stretch and back to
   the first point, so the cut has a ring for the nesting, cut-order and
   crossing laws. The tip-up law does not judge a tabbed contour: the tabs
   hold it.
9. **Refusals by name on plasma.** A tab on a hole that the small-hole
   rule cuts is refused. A start or exit pick on a tabbed contour is
   refused. Under control compensation a tabbed contour uses the
   computer's offset and the notes say so, as a small hole does.
10. **The path rules read a stretch as an open run.** The rules get the
    part contour under each stretch (`sheet::tabs::under`). Each corner is
    found one time, on the stretch that passes it.
11. **Additive file words and stamps.** `tabs.auto` and `tabs.overrides`
    are absent when not set. A plasma op without tabs writes no `tabs`
    key and keeps its stamp. A waterjet or laser op with manual tabs only
    keeps its stamp bytes.

**Why**

- The issue asks for one engine, automatic spacing with corner avoidance,
  manual tabs, per-contour overrides and the bridge law on all three
  cuts.
- A tab on a corner is hard to break off and marks the part. A refusal by
  name is better than a tab in a bad place (Prime Directive).
- The plasma post strikes the torch from the torch spans. One span for
  each stretch needs no new post record and no new `.cps` hook.
- The plasma laws must not say that a tabbed part is cut free. A tip-up
  warning on a tabbed part is false, and the user then learns to ignore
  the warning.

**Considered and dropped**

- A new record type for a tabbed contour (a list of gaps beside the torch
  spans). Dropped: it changes the `.cl` text format and the project file,
  and the post needs a second source for torch on and off.
- Stretches as `Open` torch spans with new ids. Dropped: a hole inside a
  tabbed outline then has no parent, and the plasma laws refuse an inner
  contour without a parent.
- Refusal of path rules together with tabs. Dropped: corner slowdown on a
  tabbed part is a usual case. The open-run reading needs no change in
  the rules code.
- Move a tab to the next share of the ring when its own share has no
  place. Dropped: two tabs can then be near each other and a long edge
  can have none. The refusal names the tab and says what to change.
- Automatic tabs on holes by default. Dropped: a slug is waste. A user
  who wants to hold a slug states an override.
- The same reorder of stretches in the waterjet generator. Dropped for
  this PR: it moves the recorded waterjet golden for no safety gain. The
  plasma generator is new, so it has the better order from the start.

**What it would cost to change later**

- The 30 degree corner threshold and the one-kerf-width clearance are
  constants in `sheet/tabs_auto.rs`. A change moves automatic tab
  positions, and so the stamp-less geometry of saved cuts on the next
  generate. It moves no file format.
- An override that names a contour by an entity, not by a point, needs a
  new file word. The point form can stay beside it.
- The hops over the tabs of a tabbed plasma contour are not judged by the
  tip-up law. They start and end in the waste beside one tab. If a law
  for them is wanted, `PlasmaProgram` needs the hops as a list.
