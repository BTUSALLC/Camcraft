//! #5488: one operation, one state. The Properties band and pill, the
//! Browser pill and row, and the status line read the same count and the
//! same word, and an operation that the post refuses never reads "OK" or
//! "Up to date".
//! Gate map: covers ui::operation_state, ui::egui_app::op_page
//! (status_text), workspace::fold_state and browser_tree.
//! Provenance: our own tests; no HSMWorks material involved.

use super::pane_fold::{chip_texts, seeded};
use super::*;
use crate::egui_app::layout::Tone;
use crate::egui_app::op_page;
use crate::operation_state::{OperationState, Word};

const BULLET: &str = "\u{b7}";

fn contour_state(h: &pane_fold::H) -> OperationState {
    let w = &h.state().state.world;
    let e = model::find_by_name(w, "Contour1").expect("the seed's op");
    OperationState::of(w, &e)
}

fn browser_row_suffix(h: &pane_fold::H) -> String {
    let (rows, _) = panes::browser_rows(&h.state().state);
    rows.iter().find(|r| r.label == "Contour1").map(|r| r.suffix.clone()).expect("the op row")
}

/// Fold both side panes so that their pills paint, and run.
fn fold_both(h: &mut pane_fold::H) {
    crate::actions::target(&mut h.state_mut().state, UiTarget::Operation("Contour1".into()));
    h.run_steps(2);
    assert!(h.state_mut().dock.fold(&Tab::Browser));
    assert!(h.state_mut().dock.fold(&Tab::Properties));
    h.run_steps(3);
}

#[test]
fn all_surfaces_show_the_same_count_and_state_for_the_seed() {
    let mut h = seeded();
    let os = contour_state(&h);
    assert_eq!(os.word, Word::PostRefused, "the seed's shank hits stop the post: {os:?}");
    assert!(os.warnings > 1 && os.refusing > 0 && os.refusing <= os.warnings, "{os:?}");
    let n = os.warnings;

    // The Properties band.
    let (line, tone, _) = op_page::status_text(&h.state().state, "Contour1");
    assert!(line.starts_with("Post refused"), "the band names the refusal: {line}");
    assert!(line.ends_with(&format!("{BULLET} {n} warnings")), "the band's count: {line}");
    assert!(!line.contains("OK"), "{line}");
    assert_eq!(tone, Tone::Error, "{line}");

    // The Browser row.
    let suffix = browser_row_suffix(&h);
    assert!(suffix.contains("POST REFUSED") && suffix.contains(&format!("{n} warnings")), "{suffix}");

    // Both pills.
    fold_both(&mut h);
    let browser = chip_texts(&h, &Tab::Browser);
    let want = format!("\u{26A0} 1 post refused {BULLET} {n} warnings");
    assert!(browser.contains(&want), "the Browser pill: {browser:?}");
    let props = chip_texts(&h, &Tab::Properties);
    let want = format!("\u{26A0} Post refused {BULLET} {n} warnings");
    assert!(props.contains(&want), "the Properties pill: {props:?}");
    assert!(!props.iter().any(|t| t.contains("Up to date")), "{props:?}");

    // The status line after a generation.
    h.state_mut().state.pending.push_back(CommandKind::GenerateOperation("Contour1".into()));
    h.run_steps(3);
    let status = h.state().state.status.clone();
    assert!(status.contains(&format!("{n} warning(s)")), "the status line's count: {status}");
    assert!(status.contains("stop the post"), "the status line names the refusal: {status}");
}

#[test]
fn an_operation_the_post_refuses_shows_the_refused_state_in_band_pill_and_row() {
    let mut h = seeded();
    let os = contour_state(&h);
    assert!(os.refusing > 0, "the seed is refused: {os:?}");
    let (_, _, details) = op_page::status_text(&h.state().state, "Contour1");
    let last = details.last().cloned().unwrap_or_default();
    assert_eq!(last, format!("{} of {} warnings stop the post", os.refusing, os.warnings));
    assert!(browser_row_suffix(&h).contains("POST REFUSED"));
    fold_both(&mut h);
    let props = chip_texts(&h, &Tab::Properties);
    assert!(props.iter().any(|t| t.starts_with("\u{26A0} Post refused")), "{props:?}");
}

#[test]
fn a_clean_operation_still_reads_up_to_date() {
    let mut h = seeded();
    // A shallow cut (5 mm into a 15 mm flute) raises no collision warning.
    let shallow = {
        let st = &h.state().state;
        let e = model::find_by_name(&st.world, "Contour1").expect("the seed's op");
        let mut p = model::operation_of(&st.world, &e).expect("op").params;
        if let OpParams::Contour { top_z, bottom_z, .. } = &mut p {
            use camcraft_app::operation::{Height, HeightReference::TopOfStock};
            // From the stock top (no top-below-stock note), 5 mm deep.
            *top_z = Height::of(TopOfStock, 0.0);
            *bottom_z = Height::of(TopOfStock, -5.0);
        }
        p
    };
    let q = &mut h.state_mut().state.pending;
    q.push_back(CommandKind::EditOperationParams { name: "Contour1".into(), params: shallow });
    q.push_back(CommandKind::GenerateOperation("Contour1".into()));
    h.run_steps(4);
    let os = contour_state(&h);
    assert_eq!((os.word, os.warnings), (Word::UpToDate, 0), "{os:?}");
    let (line, tone, _) = op_page::status_text(&h.state().state, "Contour1");
    assert!(line.starts_with("OK"), "{line}");
    assert_eq!(tone, Tone::Ok);
    assert!(browser_row_suffix(&h).contains("ok") && !browser_row_suffix(&h).contains("REFUSED"));
    fold_both(&mut h);
    let props = chip_texts(&h, &Tab::Properties);
    assert!(props.iter().any(|t| t == "\u{2714} Up to date"), "{props:?}");
    let browser = chip_texts(&h, &Tab::Browser);
    assert!(browser.iter().any(|t| t == "\u{2714} Up to date"), "{browser:?}");
}
