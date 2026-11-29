// Provenance: clean-room checks of the catalog case multiaxis/wrapped (#2869),
// over CamCraft's own project file and posted program. Pulled into
// example_catalog.rs with `include!` so that each test keeps its name (the
// case contract test lists `catalog_multiaxis_wrapped::regenerates` and
// `catalog_multiaxis_wrapped::rebuilds`).

mod catalog_multiaxis_wrapped {
    use super::*;

    /// The three rotary kinds are saved, and each posted section turns A.
    #[test]
    fn keeps_three_rotary_operations_and_posts_a_axis_moves() {
        use camcraft_app::operation::{self, OpParams};
        use camcraft_app::{model, project, setup, world};
        let dir = repo("examples/catalog/multiaxis/wrapped");
        let w = world::new_world();
        let notes = project::load_noted(&w, &dir.join("wrapped.camproj"))
            .expect("the wrapped catalog project must load");
        assert!(notes.is_empty(), "unexpected load notes: {notes:?}");
        let mut kinds = Vec::new();
        for (name, entity) in setup::operation_order(&w) {
            assert_eq!(operation::status_of(&w, &entity), operation::OpStatus::Ok, "{name} saved cache");
            let op = model::operation_of(&w, &entity).expect("saved operation");
            kinds.push(match op.params {
                OpParams::RotaryContour { .. } => "Contour",
                OpParams::RotaryParallel { .. } => "Parallel",
                OpParams::RotaryOffset { .. } => "Offset",
                other => panic!("unexpected operation in wrapped example: {other:?}"),
            });
        }
        kinds.sort_unstable();
        assert_eq!(kinds, ["Contour", "Offset", "Parallel"]);
        let part = model::find_by_name(&w, "wrapped").expect("embedded model");
        assert!(camcraft_app::model_source::of(&w, &part).is_none(), "portable model");

        let nc = fs::read_to_string(dir.join("wrapped.nc")).expect("read wrapped.nc");
        let sections: Vec<_> = nc.split("(OPERATION: ").skip(1).collect();
        assert_eq!(sections.len(), 3, "each rotary operation must appear in the program");
        for section in sections {
            // Motion blocks: G0, G1 and the inverse-time G93 G1 of a wrapped move.
            let mut angles: Vec<f64> = section
                .lines()
                .filter(|line| line.starts_with('G'))
                .flat_map(str::split_whitespace)
                .filter_map(|word| word.strip_prefix('A')?.parse::<f64>().ok())
                .collect();
            assert!(angles.iter().all(|a| a.is_finite()), "A angles must be finite");
            angles.sort_by(f64::total_cmp);
            angles.dedup();
            assert!(angles.len() > 1, "each rotary operation must move the A axis: {section}");
        }

        // Reference rapid. Linux x86_64 posts A-51.378 and macOS arm64 posts
        // A-51.379 (#4604), so A may move by one output unit (0.001 deg).
        // X, Y and Z must match exactly. The heavy tests compare the program.
        let reference = nc.lines().any(|line| {
            let Some(rest) = line.strip_prefix("G0 X6.159 Y0 Z14.992 A") else {
                return false;
            };
            rest.parse::<f64>().is_ok_and(|a| (a + 51.3785).abs() <= 0.0006)
        });
        assert!(reference, "the wrapped program must contain the reference rapid at A-51.378 or A-51.379");
    }

    /// Case notes describe the recorded rough, including its missing allowance (#4620).
    #[test]
    fn documents_rough_radial_allowance_in_recorded_program() {
        let dir = repo("examples/catalog/multiaxis/wrapped");
        let nc = fs::read_to_string(dir.join("wrapped.nc")).expect("read wrapped.nc");
        let rough = nc
            .split("(OPERATION: ")
            .skip(1)
            .find(|section| section.starts_with("Wrap rough"))
            .expect("the recorded roughing section");
        let mut y = 0.0_f64;
        let mut z = 0.0_f64;
        let mut radii = Vec::new();
        for line in rough.lines() {
            let words: Vec<_> = line.split_whitespace().collect();
            if !words.contains(&"G0") && !words.contains(&"G1") {
                continue;
            }
            for word in &words {
                if let Some(value) = word.strip_prefix('Y') {
                    y = value.parse().expect("posted Y coordinate");
                }
                if let Some(value) = word.strip_prefix('Z') {
                    z = value.parse().expect("posted Z coordinate");
                }
            }
            if words.contains(&"G1") {
                radii.push(y.hypot(z));
            }
        }
        assert!(
            !radii.is_empty(),
            "the recorded rough must contain cutting moves"
        );
        assert!(
            radii
                .iter()
                .all(|r| r.is_finite() && (r - 10.0).abs() <= 0.05),
            "the documented roughing level must match the recorded tip radii"
        );

        let readme = fs::read_to_string(dir.join("README.md")).expect("read case notes");
        let script = fs::read_to_string(dir.join("build.camscript")).expect("read case script");
        let decision = fs::read_to_string(repo("docs/decisions/2869-wrapped-case.md"))
            .expect("read case decision");
        let min_radius = radii.iter().copied().fold(f64::INFINITY, f64::min);
        let max_radius = radii.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let measured = format!("cutting tip radii are {min_radius:.3} to {max_radius:.3} mm");
        assert!(
            readme.contains(&measured),
            "case notes must report the measured tip radius range"
        );
        assert!(
            script.contains("stock_to_leave: 0.3"),
            "the case requests a nonzero allowance"
        );
        assert!(
            readme.contains("leaves about 0 mm radially"),
            "case notes must state the recorded radial allowance"
        );
        assert!(
            !readme.contains("leaves 0.3 mm"),
            "case notes must not promise the requested allowance"
        );
        assert!(
            readme.contains("requests 0.3 mm"),
            "case notes must distinguish the request from the output"
        );
        assert!(
            readme.contains("#4620") && decision.contains("#4620"),
            "the case notes and decision must name the radial allowance defect"
        );
    }

    // #2869: about 30 s each in debug alone, too close to the 60 s budget
    // beside the other cases. The heavy lane keeps both full checks; the
    // test above pins the committed program.
    #[test]
    #[ignore = "heavy lane (#2869 multiaxis/wrapped): ~30 s in debug alone, too close to its 60 s budget under the parallel suite - run with --release -- --ignored"]
    fn regenerates() {
        run_case("multiaxis", "wrapped", "regenerates", regenerate);
    }

    #[test]
    #[ignore = "heavy lane (#2869 multiaxis/wrapped): ~30 s in debug alone, too close to its 60 s budget under the parallel suite - run with --release -- --ignored"]
    fn rebuilds() {
        run_case("multiaxis", "wrapped", "rebuilds", rebuild);
    }
}
