//! #5500 (UI revD slice 7b): the ribbon's workflow tabs, their groups with
//! the group name under the buttons, and the revD ribbon card measured
//! against the SolidCraft kit ribbon's tokens.
//! Gate map: covers ui::egui_app::panes::workflow, ui::egui_app::panes::mode_tabs, ui::egui_app::panes::ribbon_layout.
//! Provenance: our own tests over our own egui ribbon; no HSMWorks material.

use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

use crate::machine_modes::MACHINE_MODES;
use crate::ribbon_tabs::{WorkTab, tabs_for};

use super::panes::Cmd;
use super::*;

/// The commands that one workflow tab can reach at `width`: its inline
/// cells and the rows of its section doors.
fn reach(tab: WorkTab, kind: camcraft_app::machine::Kind, width: f32) -> Vec<Cmd> {
    let pal = theme::current();
    let strip = egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width, super::super::shell::RIBBON_H));
    let plan = panes::tab_plan(tab, kind, &[]);
    let (cells, _, _, drops) = panes::ribbon_cells(strip, &pal, &plan);
    let mut out: Vec<Cmd> = cells.iter().map(|c| c.cmd).filter(|c| !matches!(c, Cmd::More(_))).collect();
    for d in drops {
        out.extend(d.rows.iter().map(|(c, _)| *c));
    }
    out
}

#[test]
fn every_command_of_the_old_ribbon_is_on_one_tab() {
    for (kind, caption, _) in MACHINE_MODES {
        // The old ribbon: one row of the File, Setup, section, Modify,
        // Inspect and View groups (`ribbon_plan`, still the menus' source).
        let old: Vec<Cmd> = panes::ribbon_plan(kind, &[])
            .into_iter()
            .flat_map(|g| g.cells)
            .filter(|c| !matches!(c, Cmd::More(_)))
            .collect();
        for width in [1366.0 - 16.0, 1024.0 - 16.0] {
            let new: Vec<Cmd> = tabs_for(kind).into_iter().flat_map(|t| reach(t, kind, width)).collect();
            let lost: Vec<&Cmd> = old.iter().filter(|c| !new.contains(c)).collect();
            assert!(lost.is_empty(), "{caption} at {width}: lost {lost:?}");
        }
        // Each kind of a section has exactly one home: its own tab.
        for tab in tabs_for(kind) {
            let cells = reach(tab, kind, 1024.0 - 16.0);
            let kinds: Vec<usize> = cells.iter().filter_map(|c| if let Cmd::Create(i) = c { Some(*i) } else { None }).collect();
            let mut unique = kinds.clone();
            unique.sort_unstable();
            unique.dedup();
            assert_eq!(unique.len(), kinds.len(), "{caption} {tab:?}: a kind stands twice");
            if let WorkTab::Ops(s) = tab {
                assert_eq!(kinds.len(), s.kinds_for(kind).len(), "{caption} {tab:?}: every kind of the section");
            } else {
                assert!(kinds.is_empty(), "{caption} {tab:?}: kinds live on their section's tab");
            }
        }
    }
}

#[test]
fn the_group_name_is_under_its_buttons() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(1366.0, 768.0))
        .build_ui_state(frame, ShellUi::seeded());
    h.run();
    super::panes::select_tab(&mut h.state_mut().state, WorkTab::Ops(camcraft_app::operation::Section::Mill2D));
    h.run_steps(2);
    let texts = super::structural::painted(&h);
    let find = |want: &str| texts.iter().find(|(t, _)| t == want).map(|(_, p)| *p);
    let create = find("CREATE").expect("the CREATE caption is painted");
    let toolpath = find("TOOLPATH").expect("the TOOLPATH caption is painted");
    let output = find("OUTPUT").expect("the OUTPUT caption is painted");
    for (label, caption) in [("Generate", toolpath), ("Post", output)] {
        let cell = h.get_by_role_and_label(Role::Button, if label == "Generate" { panes::GENERATE_NAME } else { label }).rect();
        assert!(caption.y >= cell.bottom() - 1.0, "{label}: the group name stands under the button");
        assert!(caption.x >= cell.left() - 60.0 && caption.x <= cell.right() + 60.0, "{label}: under its own group");
    }
    let face = h.get_all_by_role_and_label(Role::Button, "Face").next().expect("the Face cell is on the 2D tab").rect();
    assert!(create.y >= face.bottom() - 1.0, "CREATE stands under the kinds");
    assert!(create.x < toolpath.x && toolpath.x < output.x, "the groups run left to right");
    // The captions are in capitals and none of the old anchor captions is left on the 2D tab.
    for old in ["FILE", "MODIFY", "MILLING 2D"] {
        assert!(find(old).is_none(), "{old} is not a 2D tab group");
    }
    // A window under 768 points drops the row of group names; the buttons stay.
    let mut h = Harness::builder()
        .with_size(Vec2::new(1280.0, 720.0))
        .build_ui_state(frame, ShellUi::seeded());
    h.run();
    super::panes::select_tab(&mut h.state_mut().state, WorkTab::Ops(camcraft_app::operation::Section::Mill2D));
    h.run_steps(2);
    let texts = super::structural::painted(&h);
    assert!(!texts.iter().any(|(t, _)| t == "CREATE"), "no group-name row at 720 points");
    h.get_by_role_and_label(Role::Button, panes::GENERATE_NAME);
}

#[test]
fn a_tab_click_shows_its_groups_and_the_mode_list_switches_the_machine() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(1366.0, 768.0))
        .build_ui_state(frame, ShellUi::seeded());
    h.run();
    for tab in ["Setup", "2D", "3D", "Drill", "Multi-axis", "Simulate", "Post"] {
        h.get_by_role_and_label(Role::Tab, tab);
    }
    h.get_by_role_and_label(Role::Tab, "Simulate").click();
    h.run_steps(2);
    assert_eq!(h.get_by_role_and_label(Role::Tab, "Simulate").accesskit_node().is_selected(), Some(true));
    h.get_by_role_and_label(Role::Button, "Deviate");
    h.get_by_role_and_label(Role::Tab, "Setup").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Tools");
    assert!(h.query_by_role_and_label(Role::Button, "Deviate").is_none(), "Simulate's cells left with its tab");
    // The machine mode: the button opens the list, a row switches undoably.
    let mode = format!("{}: Milling", panes::MODE_NAME);
    h.get_by_role_and_label(Role::Button, &mode).click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::MenuItem, "Turning").click();
    h.run_steps(3);
    assert_eq!(camcraft_app::machine::kind_of(&h.state().state.world), camcraft_app::machine::Kind::Lathe);
    h.get_by_role_and_label(Role::Tab, "Turn");
    assert!(h.query_by_role_and_label(Role::Tab, "3D").is_none(), "the lathe has no 3D tab");
}

#[test]
fn ribbon_height_and_button_size_come_from_the_kit_tokens() {
    use solidcraft_ui_kit::ribbon as kit;
    for t in [theme::Tokens::DARK, theme::Tokens::LIGHT] {
        assert!((t.ribbon_tab_h - kit::TAB_ROW_HEIGHT).abs() < f32::EPSILON, "the tab row is the kit's");
        assert!(
            t.cell_w <= kit::BUTTON_MAX_WIDTH && t.cell_w >= kit::BUTTON_MIN_WIDTH,
            "the button width {} is inside the kit's button widths",
            t.cell_w
        );
        assert!((t.cell_w - theme::REVD_CELL_W).abs() < f32::EPSILON);
        assert!((t.cell_h - theme::REVD_CELL_H).abs() < f32::EPSILON);
        assert!(t.cell_h < kit::BUTTON_HEIGHT, "the revD button is lower than the kit's labelled one");
        assert!((theme::ribbon_h(&t) - 88.0).abs() < f32::EPSILON, "the revD card is 88 points");
        assert!(
            (panes::ribbon_panel_h(&t, 768.0) - (88.0 + 2.0 * panes::RIBBON_GAP_Y)).abs() < f32::EPSILON,
            "a gap above and below the card"
        );
        // A shorter window drops the group-name row: the panel is no taller
        // than the old 88 points, so the 1280 x 720 pages keep their room.
        assert!(panes::ribbon_panel_h(&t, 720.0) <= 88.0, "{}", panes::ribbon_panel_h(&t, 720.0));
    }
    assert!((panes::BUTTON_MIN_W - kit::BUTTON_MIN_WIDTH).abs() < f32::EPSILON, "the narrowest button is the kit's");
    // The painted cells keep that size on the live ribbon.
    let mut h = Harness::builder()
        .with_size(Vec2::new(1366.0, 768.0))
        .build_ui_state(frame, ShellUi::seeded());
    h.run();
    super::panes::select_tab(&mut h.state_mut().state, WorkTab::Setup);
    h.run_steps(2);
    let pal = theme::current();
    for label in ["New", "Tools", "Undo", "Panels"] {
        let r = h.get_by_role_and_label(Role::Button, label).rect();
        assert!(r.width() <= pal.cell_w + 0.5 && r.width() >= panes::BUTTON_MIN_W - 0.5, "{label}: width {}", r.width());
        assert!(r.height() >= pal.cell_h - 0.5, "{label}: height {}", r.height());
    }
}
