//! #5534: the presets, the ground shadow and the ambient occlusion are rows
//! of the Settings window's Graphics section, not of the Display menu. Each
//! row changes the same state field as before and keeps the same
//! `view.json` key; an old file loads unchanged; the Display menu fits a
//! 1366 x 768 window without a scroll.
//!
//! Provenance: our own tests over our own window and menu; no vendor material.
//! Gate map: covers ui::egui_app::settings_graphics, ui::egui_app::display_menu,
//! ui::display_quality, ui::state_view, app::view through the State handoff.

use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::display_quality::QualityPreset;
use crate::egui_app::settings_graphics as rows;
use crate::egui_app::settings_window::Section;
use crate::state::DisplayMode;
use camcraft_app::view;

type Toggled = egui::accesskit::Toggled;

const PERFORMANCE: &str = QualityPreset::Performance.label();
const QUALITY: &str = QualityPreset::Quality.label();

/// A shell with the Settings window open on Graphics through real presses.
fn open_graphics(file: &std::path::Path) -> Harness<'static, ShellUi> {
    let mut h = shell_harness();
    h.state_mut().state.view_store = Some(file.to_path_buf());
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::Button, crate::egui_app::settings_drop::SETTINGS).click();
    h.run_steps(4);
    h.get_by_label(Section::Graphics.label()).click();
    h.run_steps(2);
    h
}

fn temp_file(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("camcraft-5534-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("make the test folder");
    d.join(view::FILE_NAME)
}

fn checked(h: &Harness<'static, ShellUi>, label: &str) -> Option<Toggled> {
    h.get_by_label(label).accesskit_node().toggled()
}

fn switches(h: &Harness<'static, ShellUi>) -> (bool, bool) {
    let st = &h.state().state;
    (st.ground_shadow, st.ambient_occlusion)
}

fn press(h: &mut Harness<'static, ShellUi>, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(2);
}

#[test]
fn each_graphics_switch_is_on_the_settings_page_and_sets_the_same_field() {
    let mut h = open_graphics(&temp_file("fields"));
    for label in [PERFORMANCE, QUALITY, rows::GROUND_SHADOW, rows::AMBIENT_OCCLUSION] {
        assert!(h.query_by_label(label).is_some(), "row {label:?}");
    }
    assert_eq!(switches(&h), (false, false));
    press(&mut h, rows::GROUND_SHADOW);
    assert_eq!(switches(&h), (true, false), "Ground shadow sets its field only");
    assert_eq!(checked(&h, rows::GROUND_SHADOW), Some(Toggled::True));
    press(&mut h, rows::AMBIENT_OCCLUSION);
    assert_eq!(switches(&h), (true, true));
    press(&mut h, rows::GROUND_SHADOW);
    assert_eq!(switches(&h), (false, true));
    assert!(h.state().state.settings_open, "a choice keeps the window open");
    assert!(h.state().state.pending.is_empty(), "a graphics switch is view state, never a command");
}

#[test]
fn a_preset_sets_its_switches_and_one_changed_switch_leaves_no_preset() {
    let mut h = open_graphics(&temp_file("preset"));
    let active = |h: &Harness<'static, ShellUi>| (checked(h, PERFORMANCE), checked(h, QUALITY));
    assert_eq!(active(&h), (Some(Toggled::True), Some(Toggled::False)), "the start is Performance");
    press(&mut h, QUALITY);
    assert_eq!(switches(&h), (true, true));
    assert_eq!(QualityPreset::active(h.state().state.effects()), Some(QualityPreset::Quality));
    press(&mut h, rows::AMBIENT_OCCLUSION);
    assert_eq!(switches(&h), (true, false));
    assert_eq!(active(&h), (Some(Toggled::False), Some(Toggled::False)), "no preset is active");
    press(&mut h, PERFORMANCE);
    assert_eq!(switches(&h), (false, false));
    assert!(h.state().state.pending.is_empty());
}

#[test]
fn wireframe_disables_the_two_switches_and_keeps_their_values() {
    let mut h = open_graphics(&temp_file("wire"));
    press(&mut h, QUALITY);
    let off = |h: &Harness<'static, ShellUi>, l: &str| h.get_by_label(l).accesskit_node().is_disabled();
    assert!(!off(&h, rows::GROUND_SHADOW) && !off(&h, rows::AMBIENT_OCCLUSION));
    for mode in [DisplayMode::Wireframe, DisplayMode::WireframeSeeThrough] {
        h.state_mut().state.display = mode;
        h.run_steps(2);
        assert!(off(&h, rows::GROUND_SHADOW) && off(&h, rows::AMBIENT_OCCLUSION), "{mode:?}");
        assert_eq!(switches(&h), (true, true), "the values stay for the next shaded mode");
    }
    h.state_mut().state.display = DisplayMode::Shaded;
    h.run_steps(2);
    assert!(!off(&h, rows::GROUND_SHADOW));
}

#[test]
fn the_switches_are_kept_under_the_same_view_file_keys() {
    let file = temp_file("kept");
    let mut h = open_graphics(&file);
    press(&mut h, rows::GROUND_SHADOW);
    let (prefs, note) = view::load(&file);
    assert_eq!(note, None);
    assert!(prefs.ground_shadow && !prefs.ambient_occlusion, "one switch is written at once");
    press(&mut h, QUALITY);
    let (prefs, _) = view::load(&file);
    assert!(prefs.ground_shadow && prefs.ambient_occlusion, "a preset is written at once");
    let text = std::fs::read_to_string(&file).expect("read the view file");
    assert!(text.contains("\"ground_shadow\"") && text.contains("\"ambient_occlusion\""), "the key names: {text}");
    let _ = std::fs::remove_dir_all(file.parent().expect("folder"));
}

#[test]
fn an_older_view_file_loads_the_same_values() {
    let file = temp_file("old");
    // A file written before this move: the same keys, set by the old menu.
    std::fs::write(
        &file,
        r#"{"format":"camcraft-view/1","view":{"display":"shaded","ground_shadow":true,"ambient_occlusion":false}}"#,
    )
    .expect("write the old file");
    let mut st = State::new();
    st.load_view_from(&file);
    assert!(st.ground_shadow && !st.ambient_occlusion, "the stored values are worn");
    assert_eq!(st.display, DisplayMode::Shaded);
    // And the Settings page shows them.
    let mut h = shell_harness();
    h.state_mut().state.load_view_from(&file);
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::Button, crate::egui_app::settings_drop::SETTINGS).click();
    h.run_steps(4);
    h.get_by_label(Section::Graphics.label()).click();
    h.run_steps(2);
    assert_eq!(checked(&h, rows::GROUND_SHADOW), Some(Toggled::True));
    assert_eq!(checked(&h, rows::AMBIENT_OCCLUSION), Some(Toggled::False));
    let _ = std::fs::remove_dir_all(file.parent().expect("folder"));
}

#[test]
fn the_display_menu_has_no_graphics_rows_and_fits_1366_by_768() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(1366.0, 768.0))
        .with_pixels_per_point(1.0)
        .build_ui_state(frame, ShellUi::seeded());
    h.run_steps(3);
    let button = hud(h.state()).nav_rect(viewcube::Nav::Display);
    click_viewport(&mut h, button.center());
    assert!(h.state().state.display_menu_open);
    for gone in [PERFORMANCE, QUALITY, rows::GROUND_SHADOW, rows::AMBIENT_OCCLUSION] {
        assert!(h.query_by_label(gone).is_none(), "{gone:?} left the Display menu");
    }
    // The last row and the first row both stand inside the pane, above the
    // button: nothing waits behind a scroll.
    let (top, bottom) = (h.get_by_label(crate::egui_app::display_menu::LOOK_AT_FACE), h.get_by_label(crate::egui_app::display_menu::ORTHOGRAPHIC));
    let ([_, y0], _) = h.state().state.viewport_rect;
    fn rect<'t>(n: &impl NodeT<'t>) -> egui::accesskit::Rect {
        n.accesskit_node().bounding_box().expect("bounds")
    }
    assert!(rect(&top).y0 >= f64::from(y0), "the Look at group is in view");
    assert!(rect(&bottom).y1 <= f64::from(button.min.y), "the last row is above the button, in view");
}
