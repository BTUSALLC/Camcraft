//! Capabilities are `name@major.minor`. While the major version is 0, the minor must match exactly.

use camcraft_plugin::{Capability, PluginError};
use serde_json::json;

use crate::{parse, refused_field, with};

fn cap(text: &str) -> Capability {
    Capability::parse(text).expect("capability")
}

#[test]
fn the_version_rule() {
    // Major 0: the minor must be equal.
    assert!(cap("importer@0.1").serves(&cap("importer@0.1")));
    assert!(!cap("importer@0.2").serves(&cap("importer@0.1")));
    assert!(!cap("importer@0.1").serves(&cap("importer@0.2")));
    assert!(!cap("importer@0.1").serves(&cap("importer@0.0")));
    // From major 1: an older minor of the same major is served, a newer one is not.
    assert!(cap("importer@1.3").serves(&cap("importer@1.0")));
    assert!(cap("importer@1.3").serves(&cap("importer@1.3")));
    assert!(!cap("importer@1.3").serves(&cap("importer@1.4")));
    assert!(!cap("importer@2.0").serves(&cap("importer@1.0")));
    assert!(!cap("exporter@0.1").serves(&cap("importer@0.1")));
}

#[test]
fn capability_syntax() {
    for bad in ["importer", "importer@0", "importer@0.1.0", "Importer@0.1", "importer@01.1", "@0.1", "importer@0.x"] {
        assert_eq!(Capability::parse(bad), None, "{bad:?}");
        assert_eq!(refused_field(parse(&with("/capabilities", Some(json!([bad]))))), "capabilities[0]", "{bad:?}");
    }
}

#[test]
fn a_capability_that_the_host_does_not_have_is_unsupported() {
    let newer = parse(&with("/capabilities", Some(json!(["importer@0.2"]))));
    match newer {
        Err(PluginError::Unsupported(why)) => {
            assert!(why.contains("importer 0.2") && why.contains("importer 0.1"), "{why}");
        }
        other => panic!("{other:?}"),
    }
    let older = parse(&with("/capabilities", Some(json!(["importer@0.0"]))));
    assert!(matches!(older, Err(PluginError::Unsupported(_))), "{older:?}");
    let unknown = parse(&with("/capabilities", Some(json!(["importer@0.1", "commands@0.1"]))));
    match unknown {
        Err(PluginError::Unsupported(why)) => assert!(why.contains("commands@0.1"), "{why}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_importer_must_list_the_importer_capability_once() {
    assert_eq!(refused_field(parse(&with("/capabilities", Some(json!([]))))), "capabilities");
    let twice = parse(&with("/capabilities", Some(json!(["importer@0.1", "importer@0.1"]))));
    assert_eq!(refused_field(twice), "capabilities[1]");
}
