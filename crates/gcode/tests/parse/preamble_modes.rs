//! `G97` and `G92.1` in a safety line change no reader state; `G96`, `G92`, `G92.2` and `G92.3` stay refused by name (#5214).
//! Provenance: RS-274/NGC (NISTIR 6556, `G92.1`) and the LinuxCNC G-code reference (`G92.1`, `G96`, `G97`), behaviour only.

use camcraft_gcode::{Dialect, GcodeError, ParseOptions, ReferencePositions};

use crate::parse_in_time;

fn opts(dialect: Dialect) -> ParseOptions {
    ParseOptions {
        dialect,
        references: ReferencePositions::zero(),
        ..Default::default()
    }
}

fn all_dialects() -> Vec<Dialect> {
    vec![
        Dialect::rs274(),
        Dialect::fanuc(),
        Dialect::haas(),
        Dialect::tormach(),
        Dialect::linuxcnc(),
        Dialect::grblhal(),
        Dialect::tinyg(),
        Dialect::carvera(),
    ]
}

/// A short program whose line 1 takes the extra safety words.
fn program(extra: &str) -> String {
    format!("G21 G17 G90 G94{extra}\nS1000 M3\nG0 X10 Y10\nG1 Z-1 F100\nG0 Z10\nM5\nM30\n")
}

fn refusal_in(d: &Dialect, nc: &str) -> GcodeError {
    match parse_in_time(nc, &opts(d.clone())) {
        Ok(_) => panic!("{}: expected a refusal for {nc:?}", d.name),
        Err(e) => e,
    }
}

fn is_refusal_of(e: &GcodeError, want_line: usize, want_code: &str) -> bool {
    matches!(e, GcodeError::UnsupportedCode { line, code, .. } if *line == want_line && code == want_code)
}

#[test]
fn g97_is_read_in_each_dialect_and_changes_no_state() {
    for d in all_dialects() {
        let plain = parse_in_time(&program(""), &opts(d.clone())).unwrap_or_else(|e| panic!("{}: {e:?}", d.name));
        let with = parse_in_time(&program(" G97"), &opts(d.clone()))
            .unwrap_or_else(|e| panic!("{}: G97 (spindle speed in RPM) must read: {e:?}", d.name));
        assert_eq!(with, plain, "{}", d.name);
        assert_eq!(with.final_modal.spindle_rpm, Some(1000.0), "{}: S stays RPM", d.name);
        // `G97` with its `S` on one block, as a lathe-style line writes it.
        let p = parse_in_time("G21\nG97 S1200 M3\nM5\nM30\n", &opts(d.clone()))
            .unwrap_or_else(|e| panic!("{}: {e:?}", d.name));
        assert_eq!(p.final_modal.spindle_rpm, Some(1200.0), "{}", d.name);
    }
}

#[test]
fn g96_constant_surface_speed_is_refused_by_name() {
    for d in all_dialects() {
        let e = refusal_in(&d, &program(" G96"));
        assert!(is_refusal_of(&e, 1, "G96"), "{}: {e:?}", d.name);
        assert!(e.to_string().contains("constant surface speed"), "{}: {e}", d.name);
    }
}

#[test]
fn g92_1_is_read_where_it_resets_the_g92_offsets_and_changes_no_state() {
    for d in all_dialects() {
        let reads = !matches!(d.name.as_str(), "fanuc" | "haas");
        assert_eq!(d.g92_1_resets_offsets, reads, "{}", d.name);
        if reads {
            let plain = parse_in_time(&program(""), &opts(d.clone())).unwrap_or_else(|e| panic!("{}: {e:?}", d.name));
            let with = parse_in_time(&program(" G92.1"), &opts(d.clone()))
                .unwrap_or_else(|e| panic!("{}: G92.1 must read: {e:?}", d.name));
            assert_eq!(with, plain, "{}", d.name);
            // Alone on a block, and after the program end, it is not an executable word.
            let alone = parse_in_time("G21\nG92.1\nG0 X1\nM30\n", &opts(d.clone()));
            assert!(alone.is_ok(), "{}: {alone:?}", d.name);
        } else {
            // FANUC `G92.1` presets the workpiece coordinate system: a different word.
            let e = refusal_in(&d, &program(" G92.1"));
            assert!(is_refusal_of(&e, 1, "G92.1"), "{}: {e:?}", d.name);
            assert!(e.to_string().contains("G92 offset"), "{}: {e}", d.name);
        }
    }
}

#[test]
fn g92_that_sets_or_restores_an_offset_is_still_refused_by_name() {
    for d in all_dialects() {
        for (block, code) in [
            ("G92 X0 Y0 Z0", "G92"),
            ("G92 X10", "G92"),
            ("G92", "G92"),
            ("G92.2", "G92.2"),
            ("G92.3", "G92.3"),
        ] {
            let e = refusal_in(&d, &format!("G21\nG0 X5 Y5 Z5\n{block}\nG0 X0\nM30\n"));
            assert!(is_refusal_of(&e, 3, code), "{} {block}: {e:?}", d.name);
            assert!(e.to_string().contains("G92 offset"), "{} {block}: {e}", d.name);
        }
    }
}
