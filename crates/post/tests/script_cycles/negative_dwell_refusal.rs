//! A negative cycle dwell `P` is refused when the stream is parsed (#4682).
//! Provenance: our own stream format. Gate map: `camcraft_post::post::cnc`.

use camcraft_post::post::cnc;

fn stream(p: &str) -> String {
    format!(
        "PARAM SpindleSpeed 1000\nSECTION\nTOOL 1 drill\nCYCLE DRILL X 0 Y 0 Z -10000 R 5000 ENTRY 5000 Q 0 P {p} F 200000 AT 0\n"
    )
}

#[test]
fn negative_cycle_dwell_is_refused_with_its_line() {
    let err = cnc::parse(&stream("-500")).expect_err("negative dwell must be refused");
    let msg = err.to_string();
    assert!(msg.contains("negative"), "{msg}");
    assert!(msg.contains("line 4"), "{msg}");
}

#[test]
fn zero_and_positive_cycle_dwell_still_parse() {
    assert!(cnc::parse(&stream("0")).is_ok());
    assert!(cnc::parse(&stream("500")).is_ok());
}
