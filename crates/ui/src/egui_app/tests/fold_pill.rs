//! #5230 (revD slice 4): a folded side pane shows as a pill at its own top
//! corner of the view. The pill keeps the chip's accessible name, says the
//! pane's state as text with a glyph (Properties also names the open
//! operation), and one click on it unfolds the pane. The fold stays view
//! state: the click adds no command and no history entry.
//! Gate map: covers ui::egui_app::workspace::fold_pill and
//! camcraft_ui_kit::pill (the pill).
//! Provenance: our own tests, specced from the egui_kittest vendored
//! sources; no HSMWorks material involved.

use camcraft_ui_kit::fold::chip_label;
use egui_kittest::kittest::NodeT;

use super::layout::leaf_rect;
use super::*;
use crate::state::UiTarget;

type H = Harness<'static, ShellUi>;

/// The plan's target screen (#4245): 1366 x 768, the demo document, with
/// Contour1 open in Properties.
fn seeded() -> H {
    let mut h = Harness::builder()
        .with_size(Vec2::new(1366.0, 768.0))
        .build_ui_state(frame, ShellUi::seeded());
    h.run_steps(3);
    crate::actions::target(&mut h.state_mut().state, UiTarget::Operation("Contour1".into()));
    h.run_steps(2);
    h
}

fn fold_both(h: &mut H) {
    for tab in [Tab::Browser, Tab::Properties] {
        assert!(h.state_mut().dock.fold(&tab), "{} folds", tab.title());
    }
    h.run_steps(4);
}

fn pill(h: &H, title: &str) -> Option<egui::Rect> {
    h.query_by_role_and_label(egui::accesskit::Role::Button, &chip_label(title)).map(|n| n.rect())
}

fn texts_on(h: &H, r: egui::Rect) -> Vec<String> {
    super::structural::painted(h).into_iter().filter(|(_, p)| r.expand(1.0).contains(*p)).map(|(t, _)| t).collect()
}

#[test]
fn a_folded_card_shows_as_a_pill_at_its_corner_of_the_view() {
    let mut h = seeded();
    assert!(pill(&h, "Browser").is_none() && pill(&h, "Properties").is_none(), "open panes draw no pill");
    fold_both(&mut h);
    let view = leaf_rect(&h.state().dock, &Tab::Viewport).expect("the viewport");
    let Some(b) = pill(&h, "Browser") else { panic!("the folded browser draws its pill") };
    let Some(p) = pill(&h, "Properties") else { panic!("the folded properties pane draws its pill") };
    for (title, r) in [("Browser", b), ("Properties", p)] {
        assert!(view.contains_rect(r), "{title}: the pill {r:?} is on the view {view:?}");
        assert!(r.height() < 40.0 && r.width() > r.height(), "{title}: a pill, not a pane-high chip: {r:?}");
    }
    assert!(b.right() < view.center().x && p.left() > view.center().x, "each at its own side: {b:?} {p:?}");
    let browser = texts_on(&h, b);
    assert!(browser.iter().any(|t| t == "Browser"), "the pill names its pane: {browser:?}");
    assert!(browser.iter().any(|t| t.starts_with('\u{26A0}')), "the counts as text with a glyph: {browser:?}");
    let props = texts_on(&h, p);
    assert!(props.iter().any(|t| t == "Contour1"), "the Properties pill names the operation: {props:?}");
    assert!(props.iter().any(|t| t == "\u{2714} Up to date"), "and its state: {props:?}");
}

#[test]
fn a_click_on_the_pill_unfolds_the_card_without_a_command() {
    let mut h = seeded();
    let open = leaf_rect(&h.state().dock, &Tab::Browser).expect("docked").width();
    let history = h.state().state.history.done_len();
    fold_both(&mut h);
    // A real pointer click: the pill stands on the view, so the press must
    // be the pill's and never a pick in the viewport under it.
    let Some(at) = pill(&h, "Browser").map(|r| r.center()) else { panic!("the folded browser draws its pill") };
    set_pos(&mut h, at);
    h.run_steps(2);
    button_at(&mut h, egui::PointerButton::Primary, at, true);
    button_at(&mut h, egui::PointerButton::Primary, at, false);
    h.run_steps(3);
    assert!(!h.state().dock.is_folded(&Tab::Browser), "one click on the pill unfolds");
    let now = leaf_rect(&h.state().dock, &Tab::Browser).expect("docked").width();
    assert!((now - open).abs() < 2.0, "back at its open width {open}: {now}");
    assert!(pill(&h, "Browser").is_none(), "the pill goes with the fold");
    assert!(h.state().dock.is_folded(&Tab::Properties), "the other card stays folded");
    let st = &h.state().state;
    assert!(st.pending.is_empty(), "a fold is view state, not a command: {:?}", st.pending);
    assert_eq!(st.history.done_len(), history, "the unfold adds no history entry");
}

#[test]
fn the_pill_keeps_its_accessible_name() {
    let mut h = seeded();
    fold_both(&mut h);
    for title in ["Browser", "Properties"] {
        let name = chip_label(title);
        let node = h.get_by_role_and_label(egui::accesskit::Role::Button, &name);
        assert_eq!(node.accesskit_node().role(), egui::accesskit::Role::Button, "{name}");
        assert!(!node.accesskit_node().is_disabled(), "{name} is enabled");
    }
}

fn viewport_bar_drawn(h: &H) -> bool {
    super::structural::painted(h).iter().any(|(t, _)| t == "Viewport")
}

/// revD slice 4: with both panes folded no empty edge strip is left and
/// the view takes the room. #5229 (slice 3b): the view is no card any
/// more, so it has no "Viewport" tab bar at all - open or folded.
#[test]
fn folded_panes_leave_no_edge_strip_and_no_viewport_tab_bar() {
    let mut h = seeded();
    assert!(!viewport_bar_drawn(&h), "open panes: the view has no tab bar (revD)");
    let d = &h.state().dock;
    let (Some(body), Some(card)) = (d.body_of(&Tab::Viewport), d.rect_of(&Tab::Viewport)) else { panic!("laid out") };
    assert!((body.top() - card.top()).abs() < 1.0, "open panes: no tab bar height above the view: {body:?} in {card:?}");
    fold_both(&mut h);
    let d = &h.state().dock;
    for tab in [Tab::Browser, Tab::Properties] {
        let w = leaf_rect(d, &tab).map_or(0.0, |r| r.width());
        assert!(w < 2.0, "{}: no strip of {w} points at the edge", tab.title());
    }
    let view = leaf_rect(d, &Tab::Viewport).expect("the viewport");
    // The window is 1366 wide and the workspace starts 16 in from each
    // edge: nothing else may stand at the edges. (With the panes open the
    // view starts right of the browser's card and its gap.)
    assert!(view.left() < 16.0 + 1.0 && view.right() > 1366.0 - 16.0 - 1.0, "the view takes the room: {view:?}");
    assert!(!viewport_bar_drawn(&h), "no \"Viewport\" tab bar while a side pane is folded");
    // Unfolded again: still no tab bar over the view.
    h.state_mut().dock.unfold(&Tab::Browser);
    h.state_mut().dock.unfold(&Tab::Properties);
    h.run_steps(4);
    assert!(!h.state().dock.is_folded(&Tab::Browser), "unfolded");
    assert!(!viewport_bar_drawn(&h), "unfolded: no tab bar comes back");
}

/// revD slice 4: the Properties pill names the open operation, not the
/// pane. The Browser pill names its pane (it has no subject).
#[test]
fn the_properties_pill_shows_the_operation_name_without_the_pane_title() {
    let mut h = seeded();
    fold_both(&mut h);
    let Some(p) = pill(&h, "Properties") else { panic!("the folded properties pane draws its pill") };
    let props = texts_on(&h, p);
    assert!(props.iter().any(|t| t == "Contour1"), "the operation name leads: {props:?}");
    assert!(!props.iter().any(|t| t == "Properties"), "no pane title on the pill: {props:?}");
    let Some(b) = pill(&h, "Browser") else { panic!("the folded browser draws its pill") };
    assert!(texts_on(&h, b).iter().any(|t| t == "Browser"), "the Browser pill keeps its title");
}

/// A menu item that would do nothing is not offered: the old dock's "Hide
/// tab bar" is never in a card's menu, with the panes open or folded.
/// #5229: the card's menu is the kit's panel actions menu (its "..."
/// button in the card header).
#[test]
fn the_dock_hide_tab_bar_item_is_never_offered() {
    let mut h = seeded();
    let open_properties_menu = |h: &mut H| {
        let r = h.state().dock.chrome(&Tab::Properties, workspace::Chrome::Menu).expect("the card has its menu button");
        let at = r.center();
        set_pos(h, at);
        h.run_steps(2);
        button_at(h, egui::PointerButton::Primary, at, true);
        button_at(h, egui::PointerButton::Primary, at, false);
        h.run_steps(3);
    };
    open_properties_menu(&mut h);
    assert!(h.state().dock.menu_open(), "control: with the panes open the card menu opens");
    assert!(h.query_by_label("Hide tab bar").is_none(), "open panes: no Hide tab bar item");
    let mut h = seeded();
    assert!(h.state_mut().dock.fold(&Tab::Browser));
    h.run_steps(4);
    open_properties_menu(&mut h);
    assert!(h.state().dock.menu_open(), "control: a folded pane beside, the menu opens");
    assert!(h.query_by_label("Hide tab bar").is_none(), "a folded pane: no Hide tab bar item");
}

/// The fallback: a view with no room for a pill keeps the folded card as
/// the kit's collapsed strip, so the card never leaves the window's
/// arrangement unseen. #5229: the strip is the card's header in the
/// engine (not taken out as for a pill); a click on the View door's entry
/// unfolds it. (At this 130 pt window the kit lays the strip past the
/// window edge, so its own expand button is not on screen; the door is.)
#[test]
fn a_view_without_room_for_a_pill_keeps_the_chip_in_the_strip() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(130.0, 700.0))
        .build_ui_state(frame, ShellUi::seeded());
    h.run_steps(3);
    assert!(h.state_mut().dock.fold(&Tab::Browser));
    h.run_steps(8);
    let d = &h.state().dock;
    assert!(pill(&h, "Browser").is_none(), "no pill where none fits");
    assert!(d.is_folded(&Tab::Browser), "still folded");
    assert!(d.folds().iter().all(|f| !f.pilled), "kept as the strip: {:?}", d.folds());
    let strip = leaf_rect(d, &Tab::Browser).expect("the folded card stays as its strip");
    assert!(strip.height() < 40.0, "a header strip, not a card: {strip:?}");
    h.state_mut().state.layout_request = Some(crate::state::LayoutRequest::Show(crate::state::Panel::Browser));
    h.run_steps(3);
    assert!(!h.state().dock.is_folded(&Tab::Browser), "the View door unfolds it");
}
