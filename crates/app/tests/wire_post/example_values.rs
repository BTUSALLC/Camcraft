//! #3597: a machine file marks its example guide heights and AWT with
//! `edm.example_values`; a post that uses a marked value writes a warning
//! line in the program. Provenance: our own tests over our own fixture.

use super::*;

const GUIDES: &str = "WARNING GUIDE HEIGHTS ARE EXAMPLE VALUES";
const AWT: &str = "WARNING AUTOMATIC WIRE THREADING IS AN EXAMPLE VALUE";

fn marked(values: &[&str]) -> String {
    let mut m: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture json");
    m["edm"]["example_values"] = serde_json::json!(values);
    m.to_string()
}

fn posted_lines(machine: &str, taper: f64) -> Vec<String> {
    let world = punch_doc_with(machine, Vec::new(), taper, AfterOperation::None);
    post_text(&world).lines().map(str::to_owned).collect()
}

fn warned(lines: &[String], start: &str) -> bool {
    lines.iter().any(|l| l.starts_with(&format!("({start}")))
}

#[test]
fn a_taper_through_wire_iso_reads_the_example_guide_and_awt_warnings() {
    let lines = posted_lines(&marked(&["lower_guide_z", "upper_guide_z", "awt"]), 3.0);
    assert!(warned(&lines, GUIDES), "{lines:?}");
    assert!(warned(&lines, AWT), "{lines:?}");
}

#[test]
fn an_unmarked_file_and_a_vertical_cut_write_no_guide_warning() {
    let plain = posted_lines(FIXTURE, 3.0);
    assert!(!warned(&plain, GUIDES) && !warned(&plain, AWT), "{plain:?}");
    let vertical = posted_lines(&marked(&["lower_guide_z", "upper_guide_z", "awt"]), 0.0);
    assert!(!warned(&vertical, GUIDES), "{vertical:?}");
    assert!(warned(&vertical, AWT), "AWT still threads: {vertical:?}");
}

#[test]
fn an_unknown_example_value_is_refused_by_the_file_reader() {
    for bad in [r#"["wire_diameters"]"#, r#""awt""#, "[1]"] {
        let mut m: serde_json::Value = serde_json::from_str(FIXTURE).expect("json");
        m["edm"]["example_values"] = serde_json::from_str(bad).expect("bad json");
        let err = parse_mch(&m.to_string()).expect_err(bad);
        assert!(err.contains("edm.example_values"), "{err}");
    }
}

#[test]
fn the_shipped_sodick_starter_files_mark_their_example_values() {
    for name in ["Sodick ALC400G", "Sodick AQ600L"] {
        let text = posting::builtin_machine_text(name).expect("shipped");
        let m = parse_mch(text).expect("parses");
        let marks = &m.edm.expect("edm").example_values;
        assert_eq!(marks, &["lower_guide_z", "upper_guide_z", "awt"], "{name}");
    }
}
