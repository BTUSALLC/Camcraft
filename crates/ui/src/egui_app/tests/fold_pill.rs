//! #5230 (revD slice 4): a folded side pane shows as a pill at its own top
//! corner of the view. The pill keeps the chip's accessible name, says the
//! pane's state as text with a glyph (Properties also names the open
//! operation), and one click on it unfolds the pane. The fold stays view
//! state: the click adds no command and no history entry.
//! Gate map: covers ui::egui_app::layout::fold_pill and
//! camcraft_ui_kit::pill (the pill).
//! Provenance: our own tests, specced from the egui_kittest vendored
//! sources; no HSMWorks material involved.

use camcraft_ui_kit::fold::chip_label;
use egui_kittest::kittest::NodeT;

use super::super::layout::fold;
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
        assert!(fold::fold(&mut h.state_mut().dock, &tab), "{} folds", tab.title());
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
    assert!(!fold::is_folded(&h.state().dock, &Tab::Browser), "one click on the pill unfolds");
    let now = leaf_rect(&h.state().dock, &Tab::Browser).expect("docked").width();
    assert!((now - open).abs() < 2.0, "back at its open width {open}: {now}");
    assert!(pill(&h, "Browser").is_none(), "the pill goes with the fold");
    assert!(fold::is_folded(&h.state().dock, &Tab::Properties), "the other card stays folded");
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
