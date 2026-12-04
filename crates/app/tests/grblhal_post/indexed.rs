//! #714. Shipped grblHAL A-table data, the stream's tool frame and its refusals.
//! Provenance: CamCraft's pose convention and the public references in the decision record.

use super::{cps, generic, post};
use camcraft_app::machine::parse_mch;
use camcraft_app::post::{engine, machine};
use serde_json::{Value, json};

const INDEXED: &str = include_str!("indexed.cnc");
const INDEX: &str = "A 90000 B 0 C 0";

fn table() -> Value {
    let text =
        camcraft_app::posting::builtin_machine_text("grblHAL 4-axis").expect("shipped machine");
    machine::mirror(&parse_mch(text).expect("four-axis machine mounts"))
}

fn refused(machine: &Value, stream: &str, reason: &str) -> String {
    let out = engine::run(&cps(), machine, stream).expect("script runs");
    assert!(
        out.warnings.iter().any(|w| w.contains(reason)),
        "{:?}",
        out.warnings
    );
    out.program
}

#[test]
fn indexed_a_uses_the_stream_origin_and_holds_the_turned_frame() {
    assert_eq!(post(&table(), INDEXED), include_str!("indexed.nc"));
    let modal = INDEXED.replace("F 400000 A 90000 B 0 C 0", "F 400000");
    assert_eq!(post(&table(), &modal), include_str!("indexed.nc"));
    let underside = post(&table(), &INDEXED.replace(INDEX, "A 0 B 180000 C 0"));
    assert!(
        underside.contains("G0 A180\nG0 X2 Y15\nG0 X2 Y15 Z-7\nG1 X3 Y-3 Z-11 F400"),
        "{underside}"
    );
}

#[test]
fn first_upright_cycle_returns_a_to_zero_before_xy() {
    let stream = format!(
        "{INDEXED}PARAM SectionMode 3-axis\nPARAM ClearancePlane 45\nPARAM SpindleSpeed 8000\nSECTION\nCYCLE DRILL X 15000 Y 22000 Z 28000 R 32000 F 100000\nENDSECTION\n"
    );
    let nc = post(&table(), &stream);
    assert!(
        nc.contains("G53 G0 Z0\nG0 A0\nG0 X5 Y2\nG99\nG81 X5 Y2 Z-2 R2 F100"),
        "{nc}"
    );
}

#[test]
fn a_three_axis_machine_refuses_every_explicit_rotary_pose() {
    for pose in [INDEX, "A 0 B 0 C 0"] {
        let nc = refused(
            &generic(),
            &INDEXED.replace(INDEX, pose),
            "tilted move - grblHAL post has no RTCP output",
        );
        assert!(
            !nc.lines()
                .any(|l| l.starts_with("G0 A") || l.starts_with("G1 ")),
            "{nc}"
        );
    }
}

#[test]
fn unreachable_tilt_and_out_of_travel_index_are_named() {
    let nc = refused(
        &table(),
        &INDEXED.replace(INDEX, "A 0 B 30000 C 0"),
        "cannot reach this tilt",
    );
    assert!(!nc.contains("G0 A"), "{nc}");
    let mut limited = table();
    limited["kinematics"]["static"]["rotaries"][0]["travel"] = json!([-30, 89.9999]);
    let nc = refused(&limited, INDEXED, "outside the stated grblHAL A travel");
    assert!(!nc.contains("G0 A"), "{nc}");
}

#[test]
fn wrapping_refuses_both_stated_and_changing_angles() {
    let mode = INDEXED.replace("3+2 indexed", "simultaneous 5-axis");
    let change = INDEXED.replace("F 400000 A 90000", "F 400000 A 75000");
    for stream in [mode, change] {
        let nc = refused(
            &table(),
            &stream,
            "grblHAL wrapping has no verified coordinate and feed contract",
        );
        assert!(
            !nc.contains("G0 A75")
                && !nc.contains("G93")
                && !nc.lines().any(|l| l.starts_with("G1 ")),
            "{nc}"
        );
    }
}

#[test]
fn indexed_arcs_and_cycles_refuse_before_their_upright_handlers() {
    let feed = "Feed X 13000 Y 23000 Z 41000 F 400000 A 90000 B 0 C 0";
    for (record, reason) in [
        (
            "Arc CW X 12000 Y 5000 Z 37000 F 400000 A 90000 B 0 C 0 I 12000 J 5000",
            "indexed arc",
        ),
        (
            "CYCLE DRILL X 12000 Y 5000 Z -3000 R 2000 F 100000",
            "indexed canned cycle",
        ),
    ] {
        let nc = refused(&table(), &INDEXED.replace(feed, record), reason);
        assert!(
            !nc.lines()
                .any(|l| l.starts_with("G2 ") || l.starts_with("G81 ")),
            "{nc}"
        );
    }
}

#[test]
fn index_requires_a_homed_retract_and_the_supported_table() {
    let mut unhomed = table();
    unhomed["safeRetractZ"] = Value::Null;
    assert!(
        !refused(&unhomed, INDEXED, "requires a homed machine Z safe_retract").contains("G0 A")
    );
    let mut head = table();
    head["kinematics"]["static"]["rotaries"][0]["turnsPart"] = json!(false);
    assert!(!refused(&head, INDEXED, "single work-turning A about +X").contains("G0 A"));
}
