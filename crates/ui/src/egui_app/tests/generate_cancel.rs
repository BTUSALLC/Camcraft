//! #4444: a background generation shows its live progress (overlay and
//! operation page), and Cancel stops the worker: the job's cancel flag is
//! set, and a result that comes after Cancel lands nothing - the
//! operation keeps the state it had, never a partial path.
//!
//! Gate map: covers ui::gen_worker, ui::egui_app::gen_overlay, ui::egui_app::op_page.
//! Provenance: our own tests over our own UI; no HSMWorks material.

use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Duration;

use camcraft_app::commands::GenerateOperation;

use super::super::gen_overlay::CANCEL;
use super::super::op_page::status_text;
use super::structural::painted;
use super::*;
use crate::gen_worker::{GenProgress, overlay_text};

fn overlay(h: &Harness<'static, ShellUi>) -> Option<String> {
    painted(h).into_iter().map(|(t, _)| t).find(|t| t.starts_with("Generating "))
}

#[test]
fn the_overlay_and_the_op_page_show_the_live_percent_and_it_never_goes_back() {
    let mut h = shell_harness();
    h.run();
    let (_tx, rx) = mpsc::channel();
    h.state_mut().state.gen_jobs.run_with("Contour1", rx);
    let (_, progress) = h.state().state.gen_jobs.running_handles().expect("a running job");
    h.run_steps(2);
    let text = overlay(&h).expect("the overlay shows");
    assert!(!text.contains('%') && !text.contains("step"), "no amount before the first step: {text}");
    progress.add_total(4);
    progress.add_steps(1);
    h.run_steps(2);
    let text = overlay(&h).expect("the overlay shows");
    assert!(text.starts_with("Generating Contour1 - 25 % - "), "{text}");
    let (line, _, _) = status_text(&h.state().state, "Contour1");
    assert!(line.starts_with("Generating 25 % \u{b7} "), "the op page says it: {line}");
    progress.add_total(36); // a second pass: raw 2 %, shown stays 25 %
    h.run_steps(2);
    assert!(overlay(&h).expect("shows").contains("- 25 % -"), "the percent does not go back");
    progress.complete();
    let p = h.state().state.gen_progress().expect("still running until it lands");
    assert_eq!(p.percent, Some(99), "100 % shows only when the result lands");
    let (other, _, _) = status_text(&h.state().state, "NoSuchOp");
    assert!(!other.starts_with("Generating"), "another operation is not generating: {other}");
}

#[test]
fn the_overlay_text_says_the_step_count_when_no_total_is_known() {
    let p = GenProgress { label: "Pencil1".into(), index: 1, total: 1, secs: 2.0, steps: 7, ..GenProgress::default() };
    assert_eq!(overlay_text(&p), "Generating Pencil1 - step 7 - 2 s");
    let q = GenProgress { percent: Some(42), ..p };
    assert_eq!(overlay_text(&q), "Generating Pencil1 - 42 % - 2 s");
}

#[test]
fn cancel_sets_the_workers_flag_and_a_result_after_cancel_lands_nothing() {
    let mut h = shell_harness();
    h.run();
    let before = h.state().state.history.done_len();
    let done = GenerateOperation::new(&h.state().state.world, "Contour1").expect("the seed generates");
    let (tx, rx) = mpsc::channel();
    h.state_mut().state.gen_jobs.run_with("Contour1", rx);
    let (flag, _) = h.state().state.gen_jobs.running_handles().expect("a running job");
    h.run_steps(2);
    assert!(!flag.load(Ordering::Relaxed), "not cancelled yet");
    h.get_by_label(CANCEL).click();
    h.run_steps(2);
    assert!(flag.load(Ordering::Relaxed), "Cancel tells the worker to stop at its next cancel point");
    // The race: the worker finished just as Cancel came. Its result has
    // no listener, and a later job has a channel of its own.
    let (_tx2, rx2) = mpsc::channel();
    h.state_mut().state.gen_jobs.run_with("Contour1", rx2);
    assert!(tx.send(Ok(done)).is_err(), "the cancelled job's result is dropped");
    h.run_steps(4);
    assert_eq!(h.state().state.history.done_len(), before, "no history entry from the cancelled job");
    assert!(h.state().state.gen_jobs.busy(), "the new job still runs");
}

#[test]
fn a_real_worker_cancelled_at_once_leaves_no_toolpath() {
    let mut h = shell_harness();
    h.run();
    let st = &mut h.state_mut().state;
    st.gen_jobs.background = true;
    st.pending.push_back(CommandKind::ClearToolpath("Contour1".into()));
    st.drain_actions();
    let before = st.history.done_len();
    st.pending.push_back(CommandKind::GenerateOperation("Contour1".into()));
    st.drain_actions();
    let (flag, progress) = st.gen_jobs.running_handles().expect("the worker runs");
    st.cancel_generation();
    assert!(flag.load(Ordering::Relaxed), "the worker's flag is set");
    assert!(!st.gen_jobs.busy(), "nothing runs or waits after Cancel");
    // Give the worker time to reach a cancel point or to end.
    std::thread::sleep(Duration::from_millis(200));
    for _ in 0..5 {
        st.poll_generation();
    }
    let e = model::find_by_name(&st.world, "Contour1").expect("op");
    assert!(model::toolpath_of(&st.world, &e).is_none(), "a cancelled job never lands a path");
    assert_eq!(st.history.done_len(), before, "and writes no history");
    assert!(st.status.contains("cancelled"), "{}", st.status);
    let r = progress.reading();
    assert!(r.percent != Some(100) || r.complete, "a reading of 100 % is only a complete result");
}
