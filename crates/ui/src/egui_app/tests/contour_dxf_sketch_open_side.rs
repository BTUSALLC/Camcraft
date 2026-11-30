//! Open-chain side choices through the real operation page (#4717).
//! Provenance: synthetic DXF and the existing egui AccessKit command harness.

use super::*;

#[test]
fn open_chain_side_choices_apply_undo_and_generate() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(2400.0, 1200.0))
        .build_ui_state(frame, sketch_shell());
    harness.run_steps(2);
    harness.get_by_label("open (1)").click();
    harness.run_steps(3);

    let choice = harness
        .query_all_by(|node| {
            node.role() == egui::accesskit::Role::ComboBox
                && node.value().as_deref() == Some("Centerline")
        })
        .next()
        .expect("open chain must offer a Centerline/Left/Right choice");
    choice.click();
    harness.run_steps(2);
    harness.get_by_label("Left").click();
    harness.run_steps(2);
    let target = harness.state().state.op_ui.name.clone();
    let edited = harness.state().state.op_ui.params.clone();
    let json = camcraft_app::project::params_to_json(&edited);
    assert_eq!(json["contour"]["chain_overrides"][0]["side"], "left");
    harness
        .query_all_by(|node| {
            node.role() == egui::accesskit::Role::ComboBox
                && node.value().as_deref() == Some("Left")
        })
        .next()
        .expect("Left choice")
        .click();
    harness.run_steps(2);
    harness.get_by_label("Right").click();
    harness.run_steps(2);
    let json = camcraft_app::project::params_to_json(&harness.state().state.op_ui.params);
    assert_eq!(json["contour"]["chain_overrides"][0]["side"], "right");
    harness.get_by_label("Reverse").click();
    harness.run_steps(2);

    let params = harness.state().state.op_ui.params.clone();
    let state = &mut harness.state_mut().state;
    state.pending.push_back(CommandKind::EditOperationParams {
        name: target.clone(),
        params,
    });
    state
        .pending
        .push_back(CommandKind::GenerateOperation(target.clone()));
    state.drain_actions();
    let entity = model::find_by_name(&state.world, &target).expect("operation");
    assert_eq!(
        camcraft_app::operation::status_of(&state.world, &entity),
        camcraft_app::operation::OpStatus::Ok
    );
    state.pending.push_back(CommandKind::Undo);
    state.pending.push_back(CommandKind::Undo);
    state.drain_actions();
    state.sync_ops_ui();
    let params = model::operation_of(&state.world, &entity)
        .expect("operation")
        .params;
    let json = camcraft_app::project::params_to_json(&params);
    assert!(
        json["contour"].get("chain_overrides").is_none(),
        "undo restores unset side"
    );
}


#[test]
fn open_chain_side_preview_reuses_the_frame_memo_and_tracks_tool_and_side() {
    let mut shell = sketch_shell();
    let state = &mut shell.state;
    let source = SrcRef::Entity("plate".into());
    let chain = camcraft_app::operation::sketch_chain_infos_fresh(&state.world, &source)
        .into_iter().find(|chain| !chain.closed).expect("open chain").chain;
    let mut params = contour_params();
    if let OpParams::Contour { chain_overrides, stock_to_leave, .. } = &mut params {
        *stock_to_leave = 0.125;
        *chain_overrides = vec![camcraft_app::operation::ChainOverride {
            entity: "plate".into(), chain,
            side: Some(camcraft_app::operation::ChainSide::Left), reverse: false,
        }];
    }
    state.pending.push_back(CommandKind::EditOperationParams { name: "Contour1".into(), params });
    state.drain_actions();
    let entity = model::find_by_name(&state.world, "Contour1").expect("operation");
    let mut op = model::operation_of(&state.world, &entity).expect("operation");
    let builds = crate::frame_memo::chain_builds();
    let first = crate::frame_memo::scene_scope(|| crate::frame_memo::chains_of(&state.world, "Contour1", &op));
    assert_eq!(crate::frame_memo::chain_builds() - builds, 1);
    assert_eq!(first.len(), 1);
    assert!(first[0].iter().all(|point| (point.y - 12.125).abs() < 1e-6));
    for _ in 0..4 {
        let same = crate::frame_memo::scene_scope(|| crate::frame_memo::chains_of(&state.world, "Contour1", &op));
        assert_eq!(same, first);
    }
    assert_eq!(crate::frame_memo::chain_builds() - builds, 1, "still frames build no offset");

    let tool = camcraft_app::tools::catalog().into_iter()
        .find(|(name, _)| *name == "EM-1000-4FL").expect("large tool").1;
    state.pending.push_back(CommandKind::AddTool { name: "Wide".into(), tool });
    state.drain_actions();
    op.tool = "Wide".into();
    let wider = crate::frame_memo::scene_scope(|| crate::frame_memo::chains_of(&state.world, "Contour1", &op));
    assert_eq!(crate::frame_memo::chain_builds() - builds, 2, "a changed radius rebuilds once");
    assert!(wider[0].iter().all(|point| (point.y - 15.125).abs() < 1e-6));
    if let OpParams::Contour { chain_overrides, .. } = &mut op.params {
        chain_overrides[0].side = Some(camcraft_app::operation::ChainSide::Right);
    }
    let other = crate::frame_memo::scene_scope(|| crate::frame_memo::chains_of(&state.world, "Contour1", &op));
    assert_eq!(crate::frame_memo::chain_builds() - builds, 3, "a changed side rebuilds once");
    assert!(other[0].iter().all(|point| (point.y - 4.875).abs() < 1e-6));
}
