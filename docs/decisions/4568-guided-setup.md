## #4568 - Prepare guided setup before changing the document

**Decision:** Use the existing setup, machine, stock, and WCS rules to prepare
one command batch. Finish prepares the batch again against the live document.
The first setup points to the legacy stock and WCS. A user who chooses to
change their stock, origin, or machine must confirm the effect on any existing
unassigned operations. Operation assignments stay as they were.
For an XYZ-only edit, use the stored orientation as input and normalize
the resulting pose exactly as the Setup page does when it places an origin.
Undo restores the prior pose without normalizing it again.

**Why:** History grouping combines entries after they run. It cannot roll
back a refusal or restore discarded redo entries. Preparation can refuse
before any command runs. Explicit targets also keep the active setup from
redirecting a stock or WCS edit.

**Alternatives:** Sequential edits through the active setup can leave a
partially created setup. Creating private stock and WCS for the first setup
would change where existing operations resolve their stock and origin.
Adding datum transfer, stock carry, or picked origins later would require
preparation for those inputs and their dependencies.
