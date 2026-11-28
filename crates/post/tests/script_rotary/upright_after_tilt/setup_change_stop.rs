//! #4511: a setup-change stop (M0 / M1) after a tilted section cancels
//! G43.4 before it lifts Z. A reference return under TCPM is not a safe
//! lift: FANUC B-63944EN/02, Safety Precautions warning 12, tells the
//! programmer to cancel compensation before a reference return, and
//! FANUC A-79348E p.27 says a G49 can move the tool by its offset.
//!
//! Provenance: our synthetic streams and the two posts' own Go-home
//! order; public control manuals cited in docs/decisions/4511-*.md.
//! Gate map: covers assets/posts/fanuc.cps and doosan-dnm.cps (afterOp).

use super::{dump_of, read, tilted_path, tilthead, upright_path};
use camcraft_post::post::{AfterOperation, Dump, cnc, dump, engine};
use serde_json::{Value, json};

/// The tilted section asks for the stop and names the next setup; the
/// upright section that follows opens a new preamble.
fn stop_stream(after: AfterOperation) -> Vec<cnc::Record> {
    let d = Dump {
        op_name: "Lean1",
        tool_number: 1,
        tool_name: "BN-0600",
        tool_diameter: 6.0,
        rpm: 8000.0,
        clearance_z: 20.0,
        retract_z: 10.0,
        top_z: 0.0,
        wcs: 1,
        origin: [0.0; 3],
        stock: [-50.0, 50.0, -50.0, 50.0],
        stock_top_z: 0.0,
        after,
        ..Default::default()
    };
    let mut r = dump(&tilted_path(), &d);
    r.insert(0, cnc::Record::Param { name: "SetupChange".into(), value: json!("Flip B") });
    r.extend(dump_of(&upright_path(), "Flat2", 1));
    r
}

fn words(l: &str) -> Vec<&str> {
    l.split_whitespace().filter(|w| !w.starts_with('N')).collect()
}

fn lift_at(w: &[&str]) -> bool {
    w.contains(&"G28") && w.iter().any(|v| *v == "Z0" || v.starts_with("Z"))
}

fn post(stem: &str, m: &Value, r: &[cnc::Record]) -> engine::PostOutput {
    engine::run_with(&read(&format!("assets/posts/{stem}.cps")), m, &cnc::serialize(r), &json!({ "rotaryBrake": true }))
        .unwrap_or_else(|e| panic!("{stem}: the stream posts or refuses by warning: {e}"))
}

/// Isolate the setup-change lift: the last M5 of the stopped section up
/// to and excluding the M0 / M1 that the operator sees.
fn lift_gap<'a>(lines: &'a [Vec<&'a str>], stop: &str, stem: &str, prog: &str) -> Vec<&'a [&'a str]> {
    let stop_at = lines.iter().position(|w| w.contains(&stop))
        .unwrap_or_else(|| panic!("{stem}: {stop} is written:\n{prog}"));
    let m5 = lines[..stop_at].iter().rposition(|w| w.contains(&"M5"))
        .unwrap_or_else(|| panic!("{stem}: the stopped section stops its spindle:\n{prog}"));
    lines[m5..stop_at].iter().map(Vec::as_slice).collect()
}

fn check_stop(stem: &str, after: AfterOperation, stop: &str) {
    let out = post(stem, &tilthead(), &stop_stream(after));
    assert!(out.warnings.is_empty(), "{stem}: no refusal: {:?}\n{}", out.warnings, out.program);
    let prog = &out.program;
    let lines: Vec<Vec<&str>> = prog.lines().map(words).collect();
    let arm = lines.iter().position(|w| w.contains(&"G43.4"))
        .unwrap_or_else(|| panic!("{stem}: the tilted section arms TCPM:\n{prog}"));
    let gap = lift_gap(&lines, stop, stem, prog);
    let stop_at = lines.iter().position(|w| w.contains(&stop)).expect("stop word");
    assert!(arm < stop_at, "{stem}: TCPM is armed before the stop:\n{prog}");
    let lifts: Vec<usize> = gap.iter().enumerate().filter(|(_, w)| lift_at(w)).map(|(i, _)| i).collect();
    assert_eq!(lifts.len(), 1, "{stem}: one Z lift before {stop}: {gap:?}\n{prog}");
    let cancel = gap.iter().position(|w| w.contains(&"G49"))
        .unwrap_or_else(|| panic!("{stem}: G49 before the setup-change lift:\n{prog}"));
    assert!(cancel < lifts[0], "{stem}: G49 precedes the lift, as Go home does:\n{prog}");

    // #4341: the stop already lifted Z, so the next preamble must not
    // lift a second time before the upright section's first cut.
    let next = prog.lines().position(|l| l.contains("Flat2")).expect("upright section");
    let cut = prog.lines().skip(next).position(|l| words(l).contains(&"G01"))
        .expect("upright cut") + next;
    let after_stop = &lines[stop_at + 1..cut];
    assert!(
        !after_stop.iter().any(|w| lift_at(w)),
        "{stem}: no second lift after the setup-change stop:\n{prog}"
    );
}

#[test]
fn fanuc_and_doosan_cancel_tcpm_before_the_setup_change_lift() {
    for stem in ["fanuc", "doosan-dnm"] {
        check_stop(stem, AfterOperation::ProgramStop, "M0");
        check_stop(stem, AfterOperation::OptionalStop, "M1");
    }
}

/// A machine whose Z stroke ends just above the section's exit height:
/// a Z motion caused by cancelling TCPM at the cut, or by a G28 under
/// TCPM, is outside the envelope. The post must write the safe order or
/// refuse by name. There is no silent lift under G43.4.
#[test]
fn a_tight_z_envelope_never_gets_a_lift_under_tcpm() {
    let mut m = tilthead();
    let mut tightened = false;
    if let Some(axes) = m.pointer_mut("/kinematics/static/axes").and_then(Value::as_array_mut) {
        for a in axes.iter_mut() {
            if a.get("letter").and_then(Value::as_str) == Some("Z") {
                a["travel"] = json!([-30.0, 25.0]);
                tightened = true;
            }
        }
    }
    assert!(tightened, "the tilt-head machine states a Z travel");
    for stem in ["fanuc", "doosan-dnm"] {
        let out = post(stem, &m, &stop_stream(AfterOperation::ProgramStop));
        let prog = &out.program;
        let refused = out.warnings.iter().any(|w| {
            let w = w.to_ascii_lowercase();
            w.contains("g43.4") || w.contains("tcpm") || w.contains("setup change")
        });
        if refused {
            continue;
        }
        let lines: Vec<Vec<&str>> = prog.lines().map(words).collect();
        let gap = lift_gap(&lines, "M0", stem, prog);
        let lift = gap.iter().position(|w| lift_at(w))
            .unwrap_or_else(|| panic!("{stem}: the stop lifts Z:\n{prog}"));
        let cancel = gap.iter().position(|w| w.contains(&"G49"))
            .unwrap_or_else(|| panic!("{stem}: refusal or G49 before the lift:\n{prog}"));
        assert!(cancel < lift, "{stem}: no lift while G43.4 is armed:\n{prog}");
    }
}
