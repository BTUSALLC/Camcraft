//! #5127: several models linked to one path update as one history entry.
//! Provenance: CamCraft's own linked-model fixtures.

use super::{Dir, imported, source_of};
use super::area_support;
use super::source_names::{FRONT, block, plain, reversed};
use std::path::Path;
use camcraft_app::commands::{
    DuplicateModel, ImportModel, LinkedModelUpdate, MoveModel, SetModelSource,
};
use camcraft_app::geometry::{Mesh, Point3, quat_from_yaw};
use camcraft_app::model;
use camcraft_app::operation::{AreaControls, FeatureSel, GeoSel, SrcRef};
use camcraft_app::schema::{Location, ModelSource};

fn revision(world: &flecs_ecs::prelude::World, name: &str) -> u64 {
    model::find_by_name(world, name).map_or(0, |entity| model::rev_of(world, &entity))
}

fn pose(world: &flecs_ecs::prelude::World, name: &str) -> Location {
    model::find_by_name(world, name)
        .and_then(|entity| model::transform_of(world, &entity))
        .expect(name)
}

fn face_pick(world: &flecs_ecs::prelude::World, name: &str, face: usize) -> GeoSel {
    let entity = model::find_by_name(world, name).expect(name);
    let features = model::features_of(world, &entity).expect("features");
    GeoSel {
        entity: name.to_owned(),
        feature: FeatureSel::Face(features.faces[features.facet_face[2 * face] as usize].id),
    }
}

#[test]
fn one_parsed_file_updates_every_linked_model_as_one_undo_step() {
    let dir = Dir::new("duplicate-batch");
    let (world, mut history) = imported(&dir);
    history.execute(
        &world,
        DuplicateModel::new(&world, "part", None).expect("duplicate"),
    );
    history.execute(
        &world,
        MoveModel::new(
            &world,
            "part (2)",
            Location {
                pos: Point3::new(4.0, 5.0, 6.0),
                rot: quat_from_yaw(0.4),
            },
        )
        .expect("move copy"),
    );
    let poses = [pose(&world, "part"), pose(&world, "part (2)")];

    let parsed = ImportModel::new(&dir.part()).expect("parse once");
    let plan = LinkedModelUpdate::new(&world, &parsed, &dir.part(), None)
        .expect("validated plan")
        .expect("two targets");
    assert_eq!(plan.names(), ["part".to_string(), "part (2)".to_string()]);
    history.execute(&world, plan.into_command());
    assert_eq!(revision(&world, "part"), 2);
    assert_eq!(revision(&world, "part (2)"), 2);
    assert_eq!([pose(&world, "part"), pose(&world, "part (2)")], poses);

    assert!(history.undo(&world));
    assert_eq!(revision(&world, "part"), 1);
    assert_eq!(revision(&world, "part (2)"), 1);
    assert_eq!([pose(&world, "part"), pose(&world, "part (2)")], poses);
    assert!(history.redo(&world));
    assert_eq!(revision(&world, "part"), 2);
    assert_eq!(revision(&world, "part (2)"), 2);
}

#[test]
fn linked_batch_preserves_each_link_text_and_leaves_unlinked_copies_unchanged() {
    let dir = Dir::new("duplicate-links");
    let (world, mut history) = imported(&dir);
    history.execute(
        &world,
        DuplicateModel::new(&world, "part", None).expect("duplicate"),
    );
    let project = dir.0.join("job.camproj");
    for name in ["part", "part (2)"] {
        let entity = model::find_by_name(&world, name).expect(name);
        let mut source = source_of(&world, name).expect("linked");
        source.path = "part.stl".to_string();
        camcraft_app::model_source::set(&world, &entity, Some(&source));
    }

    history.execute(
        &world,
        SetModelSource::unlink(&world, "part (2)").expect("unlink copy"),
    );
    let parsed = ImportModel::new(&dir.part()).expect("parse");
    let plan = LinkedModelUpdate::new(&world, &parsed, &dir.part(), Some(&project))
        .expect("plan")
        .expect("one target");
    assert_eq!(plan.names(), ["part".to_string()]);
    history.execute(&world, plan.into_command());
    assert_eq!(revision(&world, "part"), 2);
    assert_eq!(revision(&world, "part (2)"), 1);
    assert_eq!(
        source_of(&world, "part").map(|source| source.path),
        Some("part.stl".to_string())
    );
    assert_eq!(source_of(&world, "part (2)"), None);
    assert!(history.undo(&world));
    assert_eq!(revision(&world, "part"), 1);
    assert_eq!(revision(&world, "part (2)"), 1);
}

#[test]
fn a_relative_import_path_is_not_treated_as_a_project_relative_link() {
    let dir = Dir::new("relative-link-identity");
    let (world, mut history) = imported(&dir);
    history.execute(
        &world,
        DuplicateModel::new(&world, "part", None).expect("duplicate"),
    );
    for name in ["part", "part (2)"] {
        let entity = model::find_by_name(&world, name).expect(name);
        let mut source = source_of(&world, name).expect("linked");
        source.path = "job/part.obj".to_owned();
        camcraft_app::model_source::set(&world, &entity, Some(&source));
    }
    let project = dir.0.join("project/job.camproj");

    let process_relative = Path::new("job/part.obj");
    let from_process = camcraft_app::model_source::linked_models_at(
        &world,
        process_relative,
        Some(&project),
    )
    .expect("absolute process path");
    assert!(from_process.is_empty(), "the same text opened from the process folder is another file");

    let project_relative = project.parent().expect("project folder").join(process_relative);
    let from_project = camcraft_app::model_source::linked_models_at(
        &world,
        &project_relative,
        Some(&project),
    )
    .expect("absolute project path");
    assert_eq!(
        from_project.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
        ["part", "part (2)"]
    );
}

#[test]
fn linked_updates_keep_every_followed_pick_and_review_line_through_undo_redo() {
    let dir = Dir::new("duplicate-follow-composition");
    let world = camcraft_app::world::new_world();
    let mut history = camcraft_app::commands::History::default();
    let old = block(40.0);
    let linked = ModelSource {
        path: dir.part().to_string_lossy().into_owned(),
        sha256: "a".repeat(64),
    };
    for name in ["part", "part (2)"] {
        let mut command = ImportModel::from_mesh(name, old.clone());
        command.source = Some(linked.clone());
        command.source_faces = Some(plain(&old));
        history.execute(&world, command);
    }
    let before = [
        face_pick(&world, "part", FRONT),
        face_pick(&world, "part (2)", FRONT),
    ];
    let operation = area_support::op(
        SrcRef::Selection(before.to_vec()),
        area_support::pocket(10.0, 5.0),
        AreaControls::default(),
    );
    super::source_names::land_op(&world, "both", operation);

    let wide = block(50.0);
    let mut imported = ImportModel::from_mesh("part", wide.clone());
    imported.source = Some(ModelSource {
        sha256: "b".repeat(64),
        ..linked
    });
    imported.source_faces = Some(reversed(&wide, None));
    let plan = LinkedModelUpdate::new(&world, &imported, &dir.part(), None)
        .expect("composed plan")
        .expect("two targets");
    let report = plan.picks().expect("two follow reports");
    assert_eq!(report["models"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        super::source_names::src_of(&world, "both"),
        before.to_vec(),
        "planning leaves the world unchanged"
    );
    history.execute(&world, plan.into_command());

    let after = [
        face_pick(&world, "part", FRONT),
        face_pick(&world, "part (2)", FRONT),
    ];
    assert_ne!(before, after, "the wider mesh changes both face ids");
    assert_eq!(super::source_names::src_of(&world, "both"), after.to_vec());
    let review = super::source_names::review_of(&world, "both");
    assert_eq!(review.len(), 2, "each followed model gets one review line");
    assert!(review.iter().any(|line| line.contains("'part'")));
    assert!(review.iter().any(|line| line.contains("'part (2)'")));

    assert!(history.undo(&world));
    assert_eq!(super::source_names::src_of(&world, "both"), before.to_vec());
    assert!(super::source_names::review_of(&world, "both").is_empty());
    assert!(history.redo(&world));
    assert_eq!(super::source_names::src_of(&world, "both"), after.to_vec());
    assert_eq!(super::source_names::review_of(&world, "both").len(), 2);
}

#[test]
fn a_refused_target_rejects_the_complete_linked_batch_before_any_write() {
    let dir = Dir::new("duplicate-invalid-batch");
    let (world, mut history) = imported(&dir);
    history.execute(
        &world,
        DuplicateModel::new(&world, "part", None).expect("duplicate"),
    );
    let mut parsed = ImportModel::from_mesh("part", Mesh::from_facets(Vec::new()));
    parsed.source = source_of(&world, "part");
    let error = LinkedModelUpdate::new(&world, &parsed, &dir.part(), None)
        .err()
        .expect("empty mesh is refused");
    assert!(error.to_string().contains("empty geometry"), "{error}");
    assert_eq!(revision(&world, "part"), 1);
    assert_eq!(revision(&world, "part (2)"), 1);
}
