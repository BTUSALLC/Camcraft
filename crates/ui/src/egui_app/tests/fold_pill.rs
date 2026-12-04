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

/// revD slice 4: with both panes folded no empty edge strip is left, the
/// view takes the room, and the "Viewport" tab bar is gone. Unfolding
/// brings the bar back.
#[test]
fn folded_panes_leave_no_edge_strip_and_no_viewport_tab_bar() {
    let mut h = seeded();
    assert!(viewport_bar_drawn(&h), "open panes: the view has its tab bar");
    let bar_open = {
        let d = &h.state().dock;
        d.body_of(&Tab::Viewport).zip(d.rect_of(&Tab::Viewport)).map(|(b, c)| b.top() - c.top())
    };
    assert!(bar_open.is_some_and(|d| d > 10.0), "the tab bar takes height while open: {bar_open:?}");
    fold_both(&mut h);
    let d = &h.state().dock;
    for tab in [Tab::Browser, Tab::Properties] {
        let w = leaf_rect(d, &tab).map_or(0.0, |r| r.width());
        assert!(w < 2.0, "{}: no strip of {w} points at the edge", tab.title());
    }
    let view = leaf_rect(d, &Tab::Viewport).expect("the viewport");
    // The window is 1366 wide; the dock area starts 16 in from each edge
    // and the card gap takes half of 6 on each side: nothing else may
    // stand at the edges. (With the panes open the view starts at 16 + the
    // browser's width.)
    assert!(view.left() < 16.0 + 3.0 + 1.0 && view.right() > 1366.0 - 16.0 - 3.0 - 1.0, "the view takes the room: {view:?}");
    let (Some(body), Some(card)) = (d.body_of(&Tab::Viewport), d.rect_of(&Tab::Viewport)) else { panic!("laid out") };
    assert!((body.top() - card.top()).abs() < 1.0, "no tab bar height above the view: {body:?} in {card:?}");
    assert!(!viewport_bar_drawn(&h), "no \"Viewport\" tab bar while a side pane is folded");
    // One pane unfolded again: the view has its tab bar back.
    let mut folds = std::mem::take(&mut h.state_mut().state.pane_folds);
    h.state_mut().dock.unfold(&mut folds, &Tab::Browser);
    h.state_mut().dock.unfold(&mut folds, &Tab::Properties);
    h.state_mut().state.pane_folds = folds;
    h.run_steps(4);
    assert!(viewport_bar_drawn(&h), "unfolded: the tab bar is back");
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

/// A tab menu item that would do nothing is not offered: the dock's "Hide
/// tab bar" is never in the tab menu, with the panes open or folded.
#[test]
fn the_dock_hide_tab_bar_item_is_never_offered() {
    let mut h = seeded();
    let right_click_properties_tab = |h: &mut H| {
        let r = leaf_rect(&h.state().dock, &Tab::Properties).expect("docked");
        let at = r.left_top() + Vec2::new(40.0, 10.0);
        set_pos(h, at);
        h.run_steps(2);
        button_at(h, egui::PointerButton::Secondary, at, true);
        button_at(h, egui::PointerButton::Secondary, at, false);
        h.run_steps(3);
    };
    right_click_properties_tab(&mut h);
    assert!(h.query_by_label("Eject").is_some(), "control: with the panes open the tab menu opens");
    assert!(h.query_by_label("Hide tab bar").is_none(), "open panes: no Hide tab bar item");
    let mut h = seeded();
    assert!(h.state_mut().dock.fold(&Tab::Browser));
    h.run_steps(4);
    right_click_properties_tab(&mut h);
    assert!(h.query_by_label("Hide tab bar").is_none(), "a folded pane: no Hide tab bar item");
}

/// The fallback: a view with no room for a pill keeps the pane's chip in
/// its strip, so the unfold button never goes.
#[test]
fn a_view_without_room_for_a_pill_keeps_the_chip_in_the_strip() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(130.0, 700.0))
        .build_ui_state(frame, ShellUi::seeded());
    h.run_steps(3);
    assert!(h.state_mut().dock.fold(&Tab::Browser));
    h.run_steps(8);
    let strip = leaf_rect(&h.state().dock, &Tab::Browser).expect("docked");
    let view = leaf_rect(&h.state().dock, &Tab::Viewport).expect("the viewport");
    let Some(chip) = pill(&h, "Browser") else { panic!("the unfold button stays") };
    assert!(strip.width() > 10.0, "the strip stays where no pill fits: {strip:?}");
    assert!(strip.contains_rect(chip), "the chip {chip:?} is in the strip {strip:?}, not on the view {view:?}");
    assert!(chip.width() < 2.0 * camcraft_ui_kit::fold::CHIP_WIDTH, "a chip, not a pill: {chip:?}");
}
