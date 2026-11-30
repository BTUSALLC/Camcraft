## #4717 - Open sketch contours choose a physical side

**Decision:** Extend the existing per-chain `side` override with `left`
and `right` for an open DXF sketch chain used by 2D Contour. Reuse the
existing field in the page, MCP picks and project files; add no operation
field or crate dependency. Closed chains retain `inside`, `outside` and
their default Auto behavior. Open chains with no side override retain
the existing centerline motion under operation Side Auto. An explicit
Left/Right choice takes precedence over operation Side Inside or Outside
for that chain.

Left and Right are measured while looking along the chain after its
explicit Reverse setting. Reverse therefore changes the physical side;
the operation's climb setting chooses cutting direction without changing
the selected physical side. Resolve the placed chain, apply its explicit
reversal, and call the existing open-run offset helper at cutter radius
plus wall stock. Orient the returned ride for climb, then let the normal
open-chain generator apply the operation's cutting direction.

**Why:** The existing offset helper already owns side construction and
folded-offset refusal. The app needs only world-aware glue for the selected
chain, mounted tool and per-chain setting. Generation and preview share
that glue so they show the same tool-center ride. The UI keeps the ride
lazily in its existing bounded display memo, under the operation and
generation stamp that already includes tool geometry. Still frames reuse
it; a tool radius or side change rebuilds it. The selection memo stays
tool-independent because it resolves chain identity and side kind, not
the physical offset. A failed offset names
the sketch chain rather than silently returning to centerline.

Use the existing open-chain generator for levels, leads, entries and
links. Its existing control/wear compensation refusal still applies.
Refuse tabs and source start/exit picks by name on a sided sketch chain:
neither tab support nor source-to-offset pick mapping is added. The
legacy unset centerline keeps its existing behavior. Existing open-chain
Helix, Ramp and Arc entry fallbacks keep their named plunge notes. Adding
the chain label uses the existing error-message mapping so a located or
ghosted refusal retains its location and display path.

**Validation:** Left/Right on a closed chain and Inside/Outside on an open
chain are named refusals at the edit and pick doors, with generation as
the backstop. The Boundary controls still take material-side
Inside/Outside only; a shared enum does not make Left/Right valid there.
A per-chain override remains a 2D Contour control and is refused on other
operation kinds.

MCP parameter edits must preserve an explicit clear of the side, reversal
or override list when default-valued fields are omitted by serialization.
Keep that normalization in a small child helper and retain the existing
unknown-key validation; clearing a choice is not permission to ignore a
misspelled field.

**Persistence and caches:** Keep the existing project structure and
generator-output version. Preserve the old override digest bytes for
unset, Inside and Outside; give Left and Right distinct new digest values.
Changing a side parameter makes that operation stale through its existing
input-based stamp. The normal predecessor-path dependency is unchanged:
regenerating a different path can make a following operation stale because
its stock verification consumes that path. Old projects keep their old motion.
A new project
using Left/Right requires a build that knows those enum values; an older
build refuses the unknown value rather than guessing a material side.

**Code shape:** Put the world-aware sketch side door beside the shared
open-ride glue instead of growing the existing selection module. Move
the Boundary draft entry list and its types into a child module to keep
the edited UI files within the size limit. The existing Boundary geometry
helper holds its explicit side-validity check; the split adds no new
stock or offset algorithm.

**Dropped:** A second side field, a new motion kernel, new wall-pass
planning, path sorting, custom geometric cleanup and any allowance for
a drawn chain to cut a kept part. Existing collision, keep, gouge,
stock and post checks are unchanged.

**Cost to change later:** Supporting tabs or a picked start on an offset
run needs its own geometric mapping and negative pins. More wall passes
must use a separately specified law rather than changing this one-ride
side control. No migration is needed to add further enum values, but
older builds will continue to reject values they do not understand.
