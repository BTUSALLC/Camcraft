//! Pins of the part-in-spindle pass (#4486): the meridian laid onto X,
//! the +X mirror, and each refusal by name.
use super::*;
use crate::post::cnc;

const VOICES: &str = "partInSpindle = true;";
const MINUS: &str = "PARAM PartInSpindle 255.000000\nPARAM TableStationSide -X\nPARAM TableStationSpindle M3\n";
const PLUS: &str = "PARAM PartInSpindle 255.000000\nPARAM TableStationSide +X\nPARAM TableStationSpindle M4\n";
/// A section whose meridian lies along world X, about an origin at X 10.
const ON_X: &str = "Feed X 16000 Y 0 Z 1000 F 100000\nArc CW X 15000 Y 0 Z 0 F 100000 I 15000 K 1000\n";
/// The same cut with its meridian along world Y, as the axis fit lays it.
const ON_Y: &str = "Feed X 10000 Y 6000 Z 1000 F 100000\nArc CCW X 10000 Y 5000 Z 0 F 100000 J 5000 K 1000\n";

fn text(start: &str, params: &str, body: &str) -> String {
    format!(
        "; HSMW-CNC v1\n{start}PARAM StartZ 5.000000\nPARAM OperationName F1\nPARAM OriginX 10.000000\nPARAM OriginY 0.000000\n{params}SECTION\n{body}ENDSECTION\n"
    )
}

const START_X: &str = "PARAM StartX 18.000000\nPARAM StartY 0.000000\n";
const START_Y: &str = "PARAM StartX 10.000000\nPARAM StartY 8.000000\n";

fn run(cps: &str, stream: &str) -> Result<String, String> {
    let mut s = Script::load(cps).expect("the script loads");
    let records = cnc::parse(stream).expect("the stream parses");
    apply(records, &mut s).map(|r| cnc::serialize(&r)).map_err(|e| e.to_string())
}

fn canon(stream: &str) -> String {
    cnc::serialize(&cnc::parse(stream).expect("the stream parses"))
}

#[test]
fn a_stream_with_no_mode_passes_untouched_through_any_script() {
    let plain = text(START_Y, "", ON_Y);
    assert_eq!(run("", &plain), Ok(canon(&plain)));
}

#[test]
fn a_minus_x_station_reads_the_radius_as_plus_x_whichever_way_the_meridian_lies() {
    let on_x = text(START_X, MINUS, ON_X);
    assert_eq!(run(VOICES, &on_x), Ok(canon(&on_x)), "a meridian along X is written as it comes");
    // The meridian along Y is the same program: Y on the axis, the YZ arc an XZ arc of the other sense.
    assert_eq!(run(VOICES, &text(START_Y, MINUS, ON_Y)), Ok(canon(&on_x)));
}

#[test]
fn a_plus_x_station_is_mirrored_in_x_about_its_origin() {
    for (start, body) in [(START_X, ON_X), (START_Y, ON_Y)] {
        let out = run(VOICES, &text(start, PLUS, body)).expect("a +X station posts");
        // Program X = X - OriginX: -16 - (-10) = -6, the radius negated.
        assert!(out.contains("PARAM OriginX -10"), "{out}");
        assert!(out.contains("PARAM StartX -18"), "the chain start mirrors with it:\n{out}");
        assert!(out.contains("Feed X -16000 Y 0 Z 1000 F 100000"), "X = -r, Z as it was:\n{out}");
        assert!(out.contains("Arc CCW X -15000 Y 0 Z 0 F 100000 I -15000 K 1000"), "the XZ arc reverses, its centre mirrors:\n{out}");
        assert_eq!(out.lines().count(), canon(&text(start, PLUS, body)).lines().count(), "one record out for each record in");
    }
}

#[test]
fn a_script_that_does_not_declare_the_mode_is_refused_by_name() {
    for cps in ["", "partInSpindle = 1;"] {
        let why = run(cps, &text(START_Y, MINUS, ON_Y)).err().unwrap_or_default();
        assert!(why.contains("operation F1") && why.contains("does not declare partInSpindle"), "{cps:?}: {why}");
    }
}

#[test]
fn what_the_mode_cannot_post_is_refused_by_name() {
    let refused = |start: &str, params: &str, body: &str| run(VOICES, &text(start, params, body)).err().unwrap_or_default();
    let with = |extra: &str| refused(START_Y, &format!("{MINUS}{extra}"), ON_Y);
    assert!(with("PARAM SurfaceSpeed 200.000000\n").contains("constant surface speed (G96)"));
    assert!(with("PARAM WcsFlip X\n").contains("flipped work offset"));
    assert!(with("PARAM WcsYaw 30.000000\n").contains("rotated work offset"));
    for (params, names) in [
        ("PARAM PartInSpindle 0.000000\nPARAM TableStationSide -X\nPARAM TableStationSpindle M3\n", "length offset register"),
        ("PARAM PartInSpindle 2.500000\nPARAM TableStationSide -X\nPARAM TableStationSpindle M3\n", "length offset register"),
        ("PARAM PartInSpindle 255.000000\nPARAM TableStationSide +Y\nPARAM TableStationSpindle M3\n", "TableStationSide"),
        ("PARAM PartInSpindle 255.000000\nPARAM TableStationSpindle M3\n", "TableStationSide"),
        ("PARAM PartInSpindle 255.000000\nPARAM TableStationSide -X\nPARAM TableStationSpindle M5\n", "TableStationSpindle"),
        ("PARAM TableStationSide +X\nPARAM TableStationSpindle M3\n", "but not PartInSpindle"),
    ] {
        let why = refused(START_Y, params, ON_Y);
        assert!(why.contains("operation F1") && why.contains(names), "{params:?}: {why}");
    }
    for (body, names) in [
        ("Feed X 13000 Y 4000 Z 1000 F 100000\n", "off the spindle axis meridian"),
        ("Arc CW X 4000 Y 0 Z 1000 F 100000 I 10000 J 0\n", "an arc about the spindle axis"),
        ("Arc CW X 15000 Y 0 Z 0 F 100000 J 5000 K 1000\n", "an arc stands off the spindle axis meridian"),
        ("CYCLE DRILL X 13000 Y 0 Z -5000 R 2000 AT 0\nFeed X 13000 Y 0 Z -5000 F 100000\n", "a canned cycle off the spindle axis"),
    ] {
        let why = refused(START_Y, MINUS, body);
        assert!(why.contains("operation F1") && why.contains(names), "{body:?}: {why}");
    }
    let why = refused("PARAM StartX 10.000000\n", MINUS, ON_Y);
    assert!(why.contains("does not state StartY"), "a section states its own start point: {why}");
}

#[test]
fn state_writes_the_three_params_before_the_section_opens() {
    let mut records = cnc::parse(&text(START_Y, "", ON_Y)).expect("the stream parses");
    state(&mut records, 255, "+X", "M4");
    assert_eq!(cnc::serialize(&records), canon(&text(START_Y, PLUS, ON_Y)));
}
