# 5497 - the Display pill holds Display and four view buttons, and never hides

Chosen (unattended, #5497):
- The pill holds Display, fit all, toolpaths, iso view and the shaded / wireframe switch (`viewport_bar::PILL_NAVS`), as revD does. The pill's rule is its own: a pane width of 254 px or more gives the full pill (206 px); a narrower pane gives the Display button alone (86 px). The pill is never `None`. `viewcube::min_width` now counts the compact pill, so the hide rule no longer depends on how a host computes the view room (the same rule works with or without PR #5484).
- The other toggles (pick through, Move, Rotate, Orbit, Pan, Zoom) are rows of a "Tools" group at the end of the Display menu. World axes and projection were menu rows already. On a compact pill the four view buttons are rows of a "View buttons" group. Every row calls the button's own `viewport_bar::act`, so each keeps its effect. The gizmo slice (#5508) decides the final place of Move and Rotate.
- The fourth revD button shows a play-style icon. CamCraft has no simulate toggle in the view, so the slot holds the wireframe switch that the old pill had. Dropped: a new simulate button (out of scope, needs an action).
- The Move / Rotate controls panel is wider than the pill: it grows to 340 px, centred, never past the pane.
