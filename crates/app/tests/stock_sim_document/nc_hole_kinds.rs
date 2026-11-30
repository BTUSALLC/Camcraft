//! #3573: the reamer and the counterbore in the NC program simulation.
//! Each sweeps its body cylinder. A piloted counterbore is refused by
//! name: one cylinder from the tip would cut the pilot's length too deep.
//!
//! Gate map (#3573): covers camcraft_app::nc_sim (tools).
//!
//! Provenance: our own fixture (the suite's box stock) and our own
//! catalog tools. No vendor material.
//!
//! A submodule of the `stock_sim_document` suite (#3187).

use super::*;

fn mapped(name: &str, t: camcraft_app::tools::Tool) -> NcSimOptions {
    NcSimOptions {
        initial_position_known: true,
        tool_map: vec![(7, name.into())],
        library: vec![LibraryTool::bare(name, t)],
        ..Default::default()
    }
}

#[test]
fn nc_a_reamer_and_a_counterbore_sweep_their_body_cylinder() {
    let world = world();
    let (text, _) = face(7, 18.0, [0.0; 3], false);
    for name in ["RM-0600", "CB-1100"] {
        let report = run(&world, &text, &mapped(name, tool(name))).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(report.sections[0].tool, name);
    }
}

#[test]
fn nc_a_piloted_counterbore_is_refused_by_name() {
    let world = world();
    let (text, _) = face(7, 18.0, [0.0; 3], false);
    let mut piloted = tool("CB-1100");
    piloted.tip_diameter = 6.0;
    piloted.width = 3.0;
    assert_eq!(piloted.why_not_sane(), None, "the tool itself is sane");
    let err = run(&world, &text, &mapped("CB-P", piloted)).expect_err("no check reads the pilot");
    match &err {
        NcSimError::Refused(why) => assert!(why.contains("T7 'CB-P'") && why.contains("pilot"), "{why}"),
        other => panic!("wrong refusal: {other}"),
    }
}
