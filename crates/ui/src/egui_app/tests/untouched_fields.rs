//! #5038: a number field that is focused and left without typing writes
//! nothing - the shared click-in-and-out step of the per-page pins
//! (`untouched_fields_*`) and the `drag_row` helper pins.
//! Provenance: our own keyboard tests over the shipping pages.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

use crate::egui_app::test_harness::Harness;

/// How a focused field is left without typing.
#[derive(Clone, Copy, Debug)]
pub(in crate::egui_app) enum Leave {
    Tab,
    Enter,
    Escape,
    ClickAway,
}

pub(in crate::egui_app) const LEAVES: [Leave; 4] = [Leave::Tab, Leave::Enter, Leave::Escape, Leave::ClickAway];

/// Focus the `nth` spin button named `label`, then leave it by `leave`
/// without a key typed into it. `away` names a widget off the field for
/// `Leave::ClickAway`. The number the field reports to AccessKit keeps
/// its bits.
pub(in crate::egui_app) fn click_in_and_out<S>(h: &mut Harness<'_, S>, label: &str, nth: usize, leave: Leave, away: &str) {
    let field = |h: &Harness<'_, S>| {
        h.query_all_by_role_and_label(Role::SpinButton, label)
            .nth(nth)
            .unwrap_or_else(|| panic!("spin button {label:?} #{nth} is on the page"))
            .is_focused()
    };
    let node = |h: &Harness<'_, S>, f: &dyn Fn(&egui_kittest::Node<'_>)| {
        if let Some(n) = h.query_all_by_role_and_label(Role::SpinButton, label).nth(nth) {
            f(&n);
        }
    };
    let number = |h: &Harness<'_, S>| {
        h.query_all_by_role_and_label(Role::SpinButton, label)
            .nth(nth)
            .and_then(|n| n.accesskit_node().numeric_value())
            .map(f64::to_bits)
    };
    node(h, &|n| n.scroll_to_me());
    h.run_steps(3);
    let before = number(h);
    // A click focuses the field. A Tab from the field before can have
    // focused it already; AccessKit's focus is the fallback for a field
    // that a covering tooltip keeps from the pointer.
    if !field(h) {
        node(h, &|n| n.click());
        h.run();
    }
    if !field(h) {
        node(h, &|n| n.focus());
        h.run();
    }
    assert!(field(h), "{label}: the field takes the focus");
    match leave {
        Leave::Tab => h.key_press(Key::Tab),
        Leave::Enter => h.key_press(Key::Enter),
        Leave::Escape => h.key_press(Key::Escape),
        Leave::ClickAway => h.get_by_label(away).click(),
    }
    h.run_steps(3);
    assert!(!field(h), "{label} {leave:?}: the field is left");
    assert_eq!(number(h), before, "{label} {leave:?}: the field's number keeps its bits");
}
