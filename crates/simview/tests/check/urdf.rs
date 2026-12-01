//! #3641: `camcraft-sim check` on a `.mch` that states a URDF machine
//! model (`kinematics.default.urdf`). The machine-part collision is
//! judged on the posed URDF bodies (never "on a generated model"); a
//! move past a URDF joint `<limit>` fails with its NC line while the
//! `.mch` travel stays the program limit; a missing or bad URDF or mesh
//! refuses with exit 1 and never falls back to a generated model; a
//! `.mch` with no `urdf` block keeps the generated model.
//!
//! Gate map: covers camcraft-simview src/check.
//!
//! Provenance: our own invented gantry (`urdf_mill`); the URDF XML
//! specification is public (wiki.ros.org/urdf/XML).

use super::urdf_mill::{binary_stl, box_tris, mch, Mill, URDF, URDF_BLOCK};
use super::{at, check, program, text, tmp, STOCK, TOOLS};

/// Run the check of `extra` (see [`program`]) on the machine `m`.
fn run(m: &Mill, name: &str, extra: &str, stock: &str, more: &[&str]) -> (Option<i32>, String) {
    let nc = tmp(name, &program(extra));
    let (post, mch) = (at("assets/posts/fanuc.cps"), m.path("mill.mch"));
    let mut args = vec![nc.as_str(), "--post", &post, "--machine", &mch, "--stock", stock, "--tools", TOOLS, "--wcs", "G54=0,0,50"];
    args.extend_from_slice(more);
    let o = check(&args);
    (o.status.code(), text(&o))
}

#[test]
fn check_fails_a_urdf_machine_collision_without_the_generated_tag() {
    // Line 12 feeds to work Z-60: machine Z-10 with G54 at Z50. The
    // spindle mesh (nose at machine Z) enters the bed, whose top is Z-5.
    let m = Mill::new("crash");
    let (code, out) = run(&m, "urdf-crash.nc", "G1 Z-60. F300.\n", "-40,-20,-80,40,20,0", &[]);
    assert_eq!(code, Some(2), "{out}");
    assert!(
        out.contains("FAIL        machine model: line 12: the body of link spindle meets link bed at machine X30.000 Y0.000 Z-"),
        "{out}"
    );
    assert!(out.contains("(judged on a URDF machine model)"), "{out}");
    assert!(!out.contains("generated model"), "a URDF machine is never judged on a generated model:\n{out}");
    assert!(!out.contains("machine model: line 11"), "the cut at Z-2 is clear:\n{out}");
    // The .mch Z travel (-100..400) holds work Z-60: only the URDF bodies meet.
    assert!(out.contains("PASS        machine limits: "), "{out}");
}

#[test]
fn check_passes_a_urdf_machine_with_the_urdf_tag() {
    let m = Mill::new("pass");
    let (code, out) = run(&m, "urdf-pass.nc", "", STOCK, &["--start", "-30,0,100"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("PASS        machine model: 5 moves: the spindle side clears the work side (judged on a URDF machine model)"), "{out}");
    assert!(out.contains("PASS        mechanical limits: 5 moves: "), "{out}");
    assert!(!out.contains("generated model"), "{out}");
}

#[test]
fn check_fails_a_move_past_a_urdf_joint_limit_inside_the_mch_travel() {
    // Line 13 rapids to X270: inside the .mch X travel -300..300, past
    // the URDF stop of x_rail at 250 mm.
    let m = Mill::new("stop");
    let (code, out) = run(&m, "urdf-stop.nc", "G0 Z10.\nG0 X270.\n", STOCK, &[]);
    assert_eq!(code, Some(2), "{out}");
    assert!(
        out.contains(
            "FAIL        mechanical limits: line 13: axis X (URDF joint x_rail): the joint value 270 mm is past the mechanical limit -250..250 mm"
        ),
        "{out}"
    );
    assert_eq!(out.lines().filter(|l| l.starts_with("FAIL ")).count(), 1, "only the URDF stop fails:\n{out}");
    // The .mch travel stays the program limit, and the disagreement is a note.
    assert!(out.contains("PASS        machine limits: "), "{out}");
    assert!(
        out.contains("note        machine model: axis X (URDF joint x_rail): the URDF <limit> span 500 mm disagrees with the machine-file travel span 600 mm"),
        "{out}"
    );
    assert!(!out.contains("axis Y (URDF joint") && !out.contains("axis Z (URDF joint"), "Y and Z agree with the .mch:\n{out}");
}

#[test]
fn check_names_the_urdf_joint_limits_as_not_judged_without_a_machine_position() {
    let m = Mill::new("no-wcs");
    let nc = tmp("urdf-no-wcs.nc", &program(""));
    let (post, mch) = (at("assets/posts/fanuc.cps"), m.path("mill.mch"));
    let o = check(&[&nc, "--post", &post, "--machine", &mch, "--stock", STOCK, "--tools", TOOLS]);
    let out = text(&o);
    assert_eq!(o.status.code(), Some(3), "{out}");
    assert!(out.contains("NOT JUDGED  mechanical limits: lines 8-12: no machine position is given for G54 (--wcs)"), "{out}");
}

#[test]
fn check_refuses_a_missing_or_bad_urdf_or_mesh_with_exit_1() {
    let missing_urdf = Mill::with("no-urdf", &mch(&URDF_BLOCK.replace("gantry.urdf", "none.urdf")), URDF);
    let missing_mesh = Mill::new("no-mesh");
    missing_mesh.remove("models/spindle.stl");
    let bad_xml = Mill::with("bad-xml", &mch(URDF_BLOCK), &URDF.replace("</robot>", ""));
    let open_mesh = Mill::new("open-mesh");
    // The spindle box with one facet left out: an open surface.
    let open = box_tris([-0.04, -0.04, 0.0], [0.04, 0.04, 0.05]);
    open_mesh.write("models/spindle.stl", &binary_stl(&open[1..]));
    let cases: [(&Mill, &[&str]); 4] = [
        (&missing_urdf, &["machine model: URDF file", "none.urdf", "cannot be read"]),
        (&missing_mesh, &["machine model: URDF link spindle: mesh spindle.stl: the file is missing"]),
        (&bad_xml, &["machine model: "]),
        (&open_mesh, &["machine model: URDF link spindle: mesh spindle.stl"]),
    ];
    for (m, words) in cases {
        let (code, out) = run(m, "urdf-refused.nc", "", STOCK, &[]);
        assert_eq!(code, Some(1), "{out}");
        assert!(out.starts_with("camcraft-sim: machine "), "the refusal names the machine file:\n{out}");
        for w in words {
            assert!(out.contains(w), "the refusal does not name {w:?}:\n{out}");
        }
        assert!(!out.contains("generated model") && !out.contains("PASS") && !out.contains("panicked"), "no fallback:\n{out}");
    }
}

#[test]
fn check_keeps_the_generated_model_for_a_mch_without_urdf() {
    // The same machine with no urdf block: the URDF and mesh files are
    // beside it but are not read.
    let m = Mill::with("no-block", &mch(""), URDF);
    let (code, out) = run(&m, "urdf-no-block.nc", "", STOCK, &["--start", "-30,0,100"]);
    assert_ne!(code, Some(1), "{out}");
    assert!(out.contains("(judged on a generated model)"), "{out}");
    assert!(!out.contains("URDF"), "{out}");
    assert!(!out.contains("mechanical limits"), "only a URDF model has mechanical limits:\n{out}");
}

#[test]
fn check_names_the_model_as_not_judged_when_the_urdf_states_no_tool_link() {
    let block = URDF_BLOCK.replace(r#""tool_link": "spindle", "#, "");
    let m = Mill::with("no-tool-link", &mch(&block), URDF);
    let (code, out) = run(&m, "urdf-no-tool.nc", "", STOCK, &[]);
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("NOT JUDGED  machine model: mill.mch: the urdf block states no tool_link: the spindle side of the URDF model is not known"),
        "{out}"
    );
    assert!(!out.contains("generated model"), "{out}");
}

#[test]
fn check_fails_an_arc_whose_bulge_passes_a_urdf_joint_limit() {
    // Review of #5123, request 1. Line 14 is a half circle of radius 10
    // about X240.3 Y0: both ends are at X240.3, but the arc reaches
    // X250.3 at Y0, past the URDF stop of x_rail at 250 mm. Its chords
    // stop short of that point, so the arc's own extreme must be judged.
    let m = Mill::new("arc-stop");
    let (code, out) = run(&m, "urdf-arc-stop.nc", "G0 Z10.\nG0 X240.3 Y-10.\nG3 X240.3 Y10. I0. J10. F300.\n", STOCK, &[]);
    assert_eq!(code, Some(2), "{out}");
    assert!(
        out.contains(
            "FAIL        mechanical limits: line 14: axis X (URDF joint x_rail): the joint value 250.3 mm is past the mechanical limit -250..250 mm (at machine X250.300 Y0.000 Z60.000)"
        ),
        "{out}"
    );
    assert!(!out.contains("mechanical limits: line 13"), "the arc's start is inside the stop:\n{out}");
}
