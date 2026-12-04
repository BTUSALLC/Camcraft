# 5494 / 5495: WCS page polish and view cube caption

- Disabled quarter turns: keep the hover reason and add it as the accessible
  description (not the name, so the label "Turn X+" stays the button's name).
  Dropped: renaming the button to include the reason.
- Flip rows: `Button::new(..).selected(on)` in place of `Button::selectable`,
  so an unlit flip draws the same frame as the other page buttons.
- TOP label: reading frame is right = -X, up = -Y (FRONT above), upright from the
  default eye (+X +Y +Z). Static, so the #5434 behaviour (printed on the face,
  turns with the cube, no back-face label, pick law and 26 snaps) is unchanged.
  Dropped: a per-frame roll that would keep it upright from any view (it would
  stop the label turning with the cube).
- Caption under the disc: "<WCS word> · <view>", view named by eye side(s) with a
  0.35 component threshold, vertical first ("Top back right"). Ink is the
  viewport hint ink (theme token). The default eye is at +Y, so the name says
  "back"; the revD mockup's "front right" is a different axis convention.
