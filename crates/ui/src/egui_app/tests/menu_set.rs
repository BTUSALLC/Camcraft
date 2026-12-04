//! #4498: the menu set of revD (File, Edit, View, Operations, Window, Help),
//! the command table's mapping onto it, the View > Panels and View > Theme
//! submenus, the "…" rule for their rows, and the overflow at 700 px.
//! Gate map: covers ui::egui_app::panes.
//! Provenance: our own tests over our own menus; no vendor material.

use std::collections::BTreeSet;

use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

use super::*;

type H = Harness<'static, ShellUi>;

fn open_menu(h: &mut H, title: &str) {
    h.get_by_role_and_label(Role::Button, &format!("{title} menu")).click();
    h.run_steps(2);
}

fn button(h: &H, label: &str) -> bool {
    h.query_all_by_role_and_label(Role::Button, label).count() > 0
}

/// The menu titles, and their order, are the revD set.
#[test]
fn the_menu_titles_and_their_order_are_the_revd_set() {
    let titles: Vec<&str> = panes::Menu::ALL.iter().map(|m| m.title()).collect();
    assert_eq!(titles, ["File", "Edit", "View", "Operations", "Window", "Help"]);
}

/// Each table row with a menu is on exactly one menu, and each command of
/// the menus (the operation doors and kinds too) is listed one time.
#[test]
fn every_command_in_the_table_appears_in_exactly_one_menu() {
    let mut seen: Vec<&str> = Vec::new();
    for m in panes::Menu::ALL {
        seen.extend(panes::menu_rows(m).iter().map(|r| r.id));
    }
    let listed: BTreeSet<&str> = seen.iter().copied().collect();
    assert_eq!(listed.len(), seen.len(), "a command is on two menus: {seen:?}");
    let table: BTreeSet<&str> = panes::TABLE.iter().filter(|r| r.menu.is_some()).map(|r| r.id).collect();
    assert_eq!(listed, table, "a table command is on no menu");
    assert!(panes::TABLE.iter().all(|r| r.menu.is_some()), "each command of the table has a menu");
    assert!(panes::menu_rows(panes::Menu::Help).is_empty(), "Help lists no table command");
    for machine in crate::machine_modes::MACHINE_MODES.iter().map(|(k, _, _)| *k) {
        let cmds: Vec<String> = panes::menu_cmds(machine).into_iter().map(panes::id_of).collect();
        let once: BTreeSet<&String> = cmds.iter().collect();
        assert_eq!(once.len(), cmds.len(), "{}: a command is listed twice", machine.word());
    }
}

/// View lists Panels and Theme as submenus; Panels toggles a panel and
/// Theme queues the theme and colour-vision commands.
#[test]
fn view_menu_has_panels_and_theme_submenus() {
    let mut h = shell_harness();
    h.run();
    open_menu(&mut h, "View");
    h.get_by_role_and_label(Role::Button, "Panels").hover();
    h.run_steps(2);
    for row in ["Browser", "Properties", "Machines", "Panel setups\u{2026}", "Reset layout"] {
        assert!(button(&h, row) || h.query_by_label(row).is_some(), "View > Panels row {row:?}");
    }
    assert!(h.query_by_label("Viewport").is_some_and(|n| n.accesskit_node().is_disabled()), "the viewport row is inert");
    h.get_by_label("Machines").click();
    h.run_steps(3);
    assert!(h.state().state.panels_open.get(crate::state::Panel::Machines), "View > Panels > Machines opens the pane");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    open_menu(&mut h, "View");
    h.get_by_role_and_label(Role::Button, "Theme").hover();
    h.run_steps(2);
    for row in ["Dark", "Light", "Browse\u{2026}", "Colour vision"] {
        assert!(h.query_by_label(row).is_some() || button(&h, row), "View > Theme row {row:?}");
    }
    h.get_by_label("Light").click();
    h.run_steps(3);
    assert_eq!(
        camcraft_app::commands::theme_of(&h.state().state.world),
        camcraft_app::schema::ThemeRef::Named("light".to_owned()),
        "View > Theme > Light selects the light theme"
    );
}

/// The submenu rows follow the "…" rule too: Panel setups and Browse open a
/// dialog or a prompt, and no other row of the two submenus ends with it.
#[test]
fn submenu_rows_end_with_an_ellipsis_only_where_they_open_a_dialog() {
    assert_eq!(panes::dots("Panel setups..."), "Panel setups\u{2026}");
    assert_eq!(panes::dots("Browse..."), "Browse\u{2026}");
    assert_eq!(panes::dots("Reset layout"), "Reset layout");
    let h = shell_harness();
    let mut texts: Vec<String> = crate::egui_app::layout::ROWS.iter().map(|r| panes::dots(crate::egui_app::layout::row_label(*r))).collect();
    texts.extend(h.state().state.theme_options().iter().map(|(l, _)| panes::dots(l)));
    let dotted: Vec<&String> = texts.iter().filter(|t| t.ends_with('\u{2026}')).collect();
    assert_eq!(dotted, ["Panel setups\u{2026}", "Browse\u{2026}"], "the rows that end with the ellipsis");
    assert!(texts.iter().all(|t| !t.contains("...")), "no row ends with three dots: {texts:?}");
}

/// Window and Help open with their rows.
#[test]
fn window_and_help_menus_list_their_rows() {
    let mut h = shell_harness();
    h.run();
    open_menu(&mut h, "Window");
    for row in ["Setups", "Stock", "Origin", "Tools", "Paths", "Simulate", "Deviate"] {
        assert!(button(&h, row), "Window row {row:?}");
    }
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    open_menu(&mut h, "Help");
    assert!(button(&h, "Tips") && button(&h, "User guide"), "the Help menu lists Tips and User guide");
}

/// At 700 px the "More" menu reaches each menu that left the bar.
#[test]
fn the_700_px_overflow_still_reaches_every_menu() {
    let mut h = shell_harness();
    h.set_size(egui::Vec2::new(700.0, 768.0));
    h.run_steps(4);
    let bar_bottom = 8.0 + panes::menu_bar_h(&theme::current());
    let first_rows = [("Edit", "Undo"), ("View", "Panels"), ("Operations", "Milling 2D"), ("Window", "Setups"), ("Help", "Tips")];
    let hidden: Vec<(&str, &str)> = first_rows
        .iter()
        .copied()
        .filter(|(m, _)| h.query_by_role_and_label(Role::Button, &format!("{m} menu")).is_none_or(|n| n.rect().right() > 700.0))
        .collect();
    assert!(!hidden.is_empty(), "at 700 px a menu is in More");
    for (menu, row) in hidden {
        h.get_by_role_and_label(Role::Button, panes::MORE).click();
        h.run_steps(3);
        let door = h
            .query_all_by_role_and_label(Role::Button, menu)
            .find(|n| n.rect().top() >= bar_bottom - 1.0)
            .unwrap_or_else(|| panic!("{menu} is not in the More menu"));
        door.hover();
        h.run_steps(2);
        assert!(button(&h, row), "More > {menu} lists {row:?}");
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
    }
}
