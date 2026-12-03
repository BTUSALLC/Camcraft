//! #5232 (revD slice 6): the application bar. It draws with the kit's bar,
//! names the document in one tab and the menus by their AccessKit names,
//! and its quick actions run the same commands as the ribbon cells. Its
//! named layout test is `layout_window_app_bar`.
//! Gate map: covers ui::egui_app::panes, ui::egui_app::shell.
//! Provenance: our own tests over our own bar; no vendor material.

use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

use super::*;

type H = Harness<'static, ShellUi>;

fn create_setup(h: &mut H) {
    h.state_mut().state.pending.push_back(CommandKind::CreateSetup { name: None, datum_from: None });
    h.run();
}

/// The bar shows the app's name, the document's name in its one tab, each
/// menu by its "<title> menu" name, and its own buttons.
#[test]
fn the_app_bar_names_the_document_and_the_menus() {
    let mut h = shell_harness();
    h.run_steps(3);
    let name = panes::document_name(&h.state().state);
    assert!(name.trim_start_matches('*') == "Untitled", "a document without a file is Untitled: {name:?}");
    assert!(h.query_by_role_and_label(Role::Tab, &name).is_some(), "the one tab names the document");
    for m in panes::Menu::ALL {
        let label = format!("{} menu", m.title());
        let menu = h.get_by_role_and_label(Role::Button, &label);
        assert!(!menu.accesskit_node().is_disabled(), "{} menu is enabled", m.title());
    }
    assert_eq!(panes::FILE_MENU, "File menu");
    for b in [super::super::home::HOME, super::super::settings_drop::SETTINGS, panes::HELP, panes::FEEDBACK, "Donate", panes::HIDE_DONATE] {
        assert!(h.query_by_role_and_label(Role::Button, b).is_some(), "the app bar has no {b:?} button");
    }
    assert!(panes::HELP_URL.starts_with("https://"), "Help opens a secure link");
    let painted = super::structural::painted(&h);
    assert!(painted.iter().any(|(t, _)| t == panes::NAME), "the bar paints the app's name");
    // An edit marks the document as changed in its tab.
    create_setup(&mut h);
    let dirty = panes::document_name(&h.state().state);
    assert_eq!(dirty, "*Untitled", "an edit gives the tab the unsaved mark");
    assert!(h.query_by_role_and_label(Role::Tab, &dirty).is_some(), "the tab shows the unsaved mark");
}

/// The kit's File button opens the File menu with the table's rows.
#[test]
fn the_kit_file_button_opens_the_file_menu() {
    let mut h = shell_harness();
    h.run();
    assert!(h.query_by_role_and_label(Role::Button, "Quit").is_none(), "the File menu starts closed");
    h.get_by_role_and_label(Role::Button, panes::FILE_MENU).click();
    h.run_steps(2);
    assert!(h.query_by_role_and_label(Role::Button, "Quit").is_some(), "the File menu is open with its Quit row");
}

/// Each quick action follows its ribbon cell's enabled rule, and a click
/// runs the same command: Quick Undo takes back what the ribbon's Undo
/// takes back.
#[test]
fn a_quick_action_runs_the_same_command_as_the_ribbon() {
    let mut h = shell_harness();
    h.run_steps(3);
    let names: Vec<&str> = panes::QUICK.iter().map(|q| q.name).collect();
    assert_eq!(names, ["Quick Save", "Quick Undo", "Quick Redo"]);
    for q in &panes::QUICK {
        let live = panes::enabled(q.cmd, &h.state().state);
        let node = h.get_by_role_and_label(Role::Button, q.name);
        assert_eq!(node.accesskit_node().is_disabled(), !live, "{} follows the ribbon's enabled rule", q.name);
    }
    let mut ribbon = shell_harness();
    ribbon.run_steps(3);
    let before = h.state().state.history.done_entry_ids();
    let ribbon_before = ribbon.state().state.history.done_entry_ids();
    assert_eq!(before.len(), ribbon_before.len(), "the two shells start with the same history");
    for x in [&mut h, &mut ribbon] {
        create_setup(x);
        assert!(x.state().state.history.can_undo(), "the setup is one undoable command");
    }
    h.get_by_role_and_label(Role::Button, "Quick Undo").click();
    h.run();
    ribbon.get_by_role_and_label(Role::Button, "Undo").click();
    ribbon.run();
    let quick = &h.state().state;
    assert_eq!(quick.history.done_entry_ids(), before, "Quick Undo took the setup back");
    assert!(quick.history.can_redo(), "the setup waits for a redo");
    assert_eq!(ribbon.state().state.history.done_entry_ids(), ribbon_before, "the ribbon's Undo took the setup back");
    assert!(ribbon.state().state.history.can_redo(), "the ribbon's Undo leaves the same redo");
}

/// #1953: the bar's coarse layout at the smallest supported window. The
/// start zone runs Home, File, the quick actions, the other menus and the
/// document tab, left to right; Donate, Settings, Help and Feedback sit in
/// the right half; all are inside the bar, above the ribbon.
#[test]
fn layout_window_app_bar() {
    let mut h = shell_harness();
    h.set_size(egui::Vec2::new(1366.0, 768.0));
    h.run_steps(3);
    let bar_bottom = 8.0 + panes::menu_bar_h(&theme::current()) + 1.0;
    let width = h.ctx.content_rect().width();
    let name = panes::document_name(&h.state().state);
    let rect = |h: &H, role: Role, label: &str| h.get_by_role_and_label(role, label).rect();
    let mut start = vec![rect(&h, Role::Button, super::super::home::HOME), rect(&h, Role::Button, panes::FILE_MENU)];
    for q in &panes::QUICK {
        start.push(rect(&h, Role::Button, q.name));
    }
    for m in panes::Menu::ALL.iter().filter(|m| **m != panes::Menu::File) {
        start.push(rect(&h, Role::Button, &format!("{} menu", m.title())));
    }
    start.push(rect(&h, Role::Tab, &name));
    for pair in start.windows(2) {
        assert!(pair[0].right() <= pair[1].left() + 1.0, "start zone out of order: {:?} then {:?}", pair[0], pair[1]);
    }
    let tab = start[start.len() - 1];
    for b in ["Donate", super::super::settings_drop::SETTINGS, panes::HELP, panes::FEEDBACK] {
        let r = rect(&h, Role::Button, b);
        assert!(r.left() > width * 0.5, "{b} {r:?} sits in the right half");
        assert!(r.left() >= tab.right(), "{b} {r:?} sits right of the document tab {tab:?}; start zone {start:?}");
        start.push(r);
    }
    // The kit's own items are taller than the bar (#5232 keeps the old
    // menu-bar height): they centre on it and the panel clips them to it.
    let bar = egui::Rect::from_min_max(egui::pos2(0.0, 8.0), egui::pos2(width, bar_bottom - 1.0));
    for r in &start {
        assert!(r.center().y >= bar.top() && r.center().y <= bar.bottom(), "{r:?} leaves the bar {bar:?}");
        let shown = r.intersect(bar).height();
        assert!(shown >= r.height().min(bar.height()) - 0.5, "{r:?} shows only {shown} of its height in the bar {bar:?}");
        assert!(r.right() <= width, "{r:?} leaves the window");
    }
    for cell in ["New", "Save", "Undo", "Simulate"] {
        let r = rect(&h, Role::Button, cell);
        assert!(r.top() >= bar_bottom - 1.0, "ribbon cell {cell} {r:?} must sit under the bar");
    }
}

/// #5232 review: the bar takes no height from the pages under it. It is
/// exactly the old menu bar's height, in both themes, and at 1366x768 the
/// Boundary row of the 2D Pocket page lies inside the Properties pane's
/// visible body, above its Generate footer.
#[test]
fn layout_window_app_bar_keeps_the_menu_bar_height() {
    for t in [theme::Tokens::DARK, theme::Tokens::LIGHT] {
        let old = (t.control_height + 4.0).max(t.font_row * 1.3 + 6.0).round();
        assert_eq!(panes::menu_bar_h(&t), old.max(36.0), "the app bar is the revD height of 36 points");
    }
    // The seeded 2D Contour page ends at its Boundary row near the
    // footer at this size; the 2D Pocket page has the same row.
    for pocket in [false, true] {
        let mut h = shell_harness();
        h.set_size(egui::Vec2::new(1366.0, 768.0));
        h.run_steps(3);
        if pocket {
            super::do_not_touch::seed_part_and_offset(&mut h.state_mut().state, camcraft_app::operation::OpType::Pocket);
        } else {
            crate::actions::target(&mut h.state_mut().state, UiTarget::Operation("Contour1".into()));
        }
        h.run_steps(4);
        boundary_row_shows(&h);
    }
}

/// The Boundary row of the open operation page lies in the Properties
/// pane, inside the page body that scrolls above the footer.
fn boundary_row_shows(h: &H) {
    let bar_bottom = 8.0 + panes::menu_bar_h(&theme::current());
    for cell in ["New", "Simulate"] {
        let r = h.get_by_role_and_label(Role::Button, cell).rect();
        assert!(r.top() >= bar_bottom - 1.0, "ribbon cell {cell} {r:?} sits under the bar");
    }
    let props = super::layout::leaf_rect(&h.state().dock, &Tab::Properties).expect("the Properties pane");
    let footer = h
        .query_all_by_role_and_label(Role::Button, "Generate")
        .map(|n| n.rect())
        .find(|r| props.contains_rect(*r))
        .expect("the page's Generate button");
    let row = h.get_by_label("Boundary").rect();
    assert!(props.contains_rect(row), "the Boundary row {row:?} lies in the Properties pane {props:?}");
    // The page body scrolls above the footer: its visible bottom is the
    // bottom of its scroll bar, when the body overflows; else the whole
    // body shows above the footer.
    let body_bottom = h
        .query_all_by_role(Role::ScrollBar)
        .map(|n| n.rect())
        .filter(|r| props.contains_rect(*r) && r.bottom() <= footer.top())
        .map(|r| r.bottom())
        .fold(footer.top(), f32::min);
    let ink = boundary_ink(h, props);
    assert!(row.top() < body_bottom, "the Boundary row {row:?} starts above the page body's bottom {body_bottom}");
    // The glyph mesh carries a one-point anti-alias feather.
    assert!(ink.bottom() <= body_bottom + 1.0, "the Boundary title's ink {ink:?} is cut at the page body's bottom {body_bottom}");
}

/// The ink bounds of the painted "Boundary" title in the Properties pane.
fn boundary_ink(h: &H, props: egui::Rect) -> egui::Rect {
    fn walk(shape: &egui::Shape, props: egui::Rect, out: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == "Boundary" => {
                let ink = t.galley.mesh_bounds.translate(t.pos.to_vec2());
                if props.contains(ink.center()) {
                    out.push(ink);
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, props, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for s in &h.output().shapes {
        walk(&s.shape, props, &mut out);
    }
    out.into_iter().next().expect("the painted Boundary title")
}
