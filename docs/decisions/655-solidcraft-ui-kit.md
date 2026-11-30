## #655 - Use the SolidCraft UI kit from a pinned git revision

**Permission.** SolidCraft's `LICENSE-BRAND` covers its UI kit
(`crates/ui-kit`), look (`crates/look`) and theme (`crates/theme`). Section
3a requires the maintainers' written permission before another program links
to them. CamCraft asked for that permission in
tangency-labs/solidcraft#15340 (2026-11-12). The NeoTech/Camcraft maintainer
reported the answer on Discord on 2026-11-29:

> "we got OK on using Solidcrafts-UI kit, so we could look at reusing that
> skinning model, should be a complete look n feel essentially"

This entry records that grant as the written permission of `LICENSE-BRAND`
3a. The grant covers use of the kit in CamCraft. It does not cover the
SolidCraft name, logo or app icon (3d): CamCraft does not use them.

**What is used.**

| Item | Source | Licence |
|---|---|---|
| `solidcraft-ui-kit` 0.53.0 | git `https://github.com/tangency-labs/solidcraft` (upstream SolidCraft, no fork commits), rev `93b055fe32389f43c3dcffe5593ed1097a174eed` (head of `main` on 2026-11-30) | `LICENSE-BRAND`, with permission (3a) |
| `solidcraft-theme` 0.53.0 | same rev | `LICENSE-BRAND`, with permission (3a) |
| `solidcraft-look` 0.53.0 (IBM Plex faces only) | same rev | `LICENSE-BRAND`, with permission (3a); the faces OFL 1.1 |
| the kit's other workspace crates (`solidcraft-ui-registry`, `-ui-text`, `-color`, `-icon-svg`, `-panel-layout`, `-space-mouse`, `-viewport`, `-viewport-egui`, `-viewport-gpu`, `-window-gpu`) | same rev, pulled in by the kit | MIT OR Apache-2.0 |
| SolidCraft's vendored solidcore (`solidcore`, `-convert`, `-record`, `-tess`) | same rev, pulled in by the viewport crates; a second copy beside camcraft-kernel's solidcore | Apache-2.0 |

The egui 0.37 family, `egui_kittest`, winit and `egui_dock` are not part of
this entry: decision `658-egui-037.md` records them. The egui family and
winit come from the same rev, and the kit needs that patched egui tree (it
reads `ViewportInfo::native_window`). An earlier trial pinned the fork
`qsmits/solidcraft` at `ca7e3ef0` (upstream `76270f28` plus two commits);
decision 658 says why neither commit is needed now, where the `DragValue`
focus-loss rule lives in CamCraft, and describes the test harness that
replaced the vendored `egui_dock`.

All SolidCraft items use the same rev. Root `Cargo.toml` takes the egui
family through `[patch.crates-io]` with that git URL and rev (#658).
`crates/ui/Cargo.toml` takes the kit, the theme and the look (#659,
`655-solidcraft-full-look.md`). `crates/ui-kit/Cargo.toml` takes the theme
for the skin. Change the rev in all places in one commit.

**Why a git rev.** The repository is public, so a git dependency gives
contributors, CI runners and the cut runner the same source without a
sibling checkout. `Cargo.lock` records the commit. This replaces the local
path dependencies of #4601 (`../solidcraft/...` and the untracked
`.local-solidcraft/` folder).

**The form seam draws kit controls (#4601, #4602).** The adapter is
`crates/ui/src/egui_app/layout/solidcraft.rs`. The seam helpers of
`layout/form.rs`, `layout/controls.rs` and `fields.rs` call it:

- `check_row` and the captioned checkbox: `solidcraft_ui_kit::checkbox`.
  The caption still toggles the box, and the value changes before the box
  draws, so paint and AccessKit agree in the same frame (#4601).
  Contour and Pocket Feeds -> Climb milling are pinned
  (`click_apply_edits_operation_through_commands`, `tests/pocket_climb.rs`).
- The seam buttons (normal and small): `solidcraft_ui_kit::button`.
- `combo` and `combo_owned`: `solidcraft_ui_kit::dropdown`. An index past
  the list with a `missing` label keeps egui's combo (the kit has no free
  text).
- The action bar's primary and secondary verbs and the tool library's
  primary button: kit buttons. Destructive verbs keep the colour-vision
  danger ink.
- The seam's number fields (`num*`, `int_range_row`, `value_with_unit`)
  and the direct ones (`drag_row`, `drag_sized_row` and the page fields
  of #5038): `solidcraft_ui_kit::number_field` under CamCraft's commit
  policy (`fields_numeric`, decision 4603). Text rows stay egui's
  `TextEdit` with the kit's input bevel.

Since the SolidCraft skin (#659, `655-solidcraft-full-look.md`)
`theme::apply_to` publishes the theme to the kit, and the kit controls draw
with SolidCraft's own tokens. (The first step, #4601/#4602, drew them under
a scoped token set filled from CamCraft's classic palette.) A kit control outside a kit row reports an empty
label. The adapter clears it, so the row's `labelled_by` name holds.

**Dropped.**

- Path dependencies on a sibling checkout: they do not build on another
  machine.
- A copy of the kit crates into this repository: `LICENSE-BRAND` 3b needs a
  separate permission to distribute the Brand Material, and a copy drifts
  from upstream. The git dependency fetches it from SolidCraft's own
  repository.
- `cargo vendor` of the full dependency closure: large, and the same
  redistribution question.
- A controls-only kit package: the kit has no such feature. The adapter
  stays in `camcraft-ui` (decision 4601).

**Notices.** `assets/ui/LICENSES.md` has the "SolidCraft UI kit" section:
the brand licence notice, the kit's other crates and the IBM Plex OFL text. The patched egui family
is in its #658 subsection.

**Cost to change later.** One rev in three manifests (root, `crates/ui`,
`crates/ui-kit`) and a `cargo update`. Removal of the kit: drop the two `crates/ui` dependencies
and the `layout/solidcraft.rs` adapter, and route the seam helpers back to
egui's widgets; the native form rows stay as the fallback.
