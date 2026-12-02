use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Output;

use super::{code, read, skill_cli, skill_dir};

fn assert_symlink_refusal(output: Output, path: &Path) {
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert_eq!(code(&output), 1, "{diagnostic}");
    assert!(diagnostic.contains("symbolic link"), "{diagnostic}");
    assert!(
        diagnostic.contains(&path.display().to_string()),
        "{diagnostic}"
    );
}

#[test]
fn skill_install_refuses_a_symlink_target_with_force() {
    for (tag, target_exists) in [("symlink-target", true), ("dangling-target", false)] {
        let d = skill_dir(tag);
        let base = d.join("base");
        let target = d.join("target.md");
        let link = base.join("SKILL.md");
        std::fs::create_dir(&base).unwrap();
        if target_exists {
            std::fs::write(&target, "keep this text").unwrap();
        }
        symlink(&target, &link).unwrap();

        let base = base.to_str().unwrap();
        assert_symlink_refusal(
            skill_cli(&d, &d, &["folder", "install", "--dir", base]),
            &link,
        );
        assert_symlink_refusal(
            skill_cli(&d, &d, &["folder", "install", "--dir", base, "--force"]),
            &link,
        );
        assert_eq!(std::fs::read_link(&link).unwrap(), target);
        if target_exists {
            assert_eq!(read(target), "keep this text");
        } else {
            assert!(!target.exists(), "the dangling link target stays absent");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn skill_install_refuses_a_symlinked_parent_directory() {
    let d = skill_dir("symlink-parent");
    let project = d.join("project");
    let target = d.join("target");
    let link = project.join(".claude");
    std::fs::create_dir(&project).unwrap();
    std::fs::create_dir(&target).unwrap();
    symlink(&target, &link).unwrap();

    assert_symlink_refusal(
        skill_cli(&project, &d, &["claude", "install"]),
        Path::new("./.claude"),
    );
    let args = [
        "folder",
        "install",
        "--dir",
        link.to_str().unwrap(),
        "--force",
    ];
    assert_symlink_refusal(skill_cli(&project, &d, &args), &link);
    assert_eq!(std::fs::read_link(&link).unwrap(), target);
    assert!(std::fs::read_dir(&target).unwrap().next().is_none());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn skill_install_refuses_a_parent_component_after_a_missing_directory() {
    let d = skill_dir("missing-parent");
    let args = ["folder", "install", "--dir", "missing/../my-skills"];
    let output = skill_cli(&d, &d, &args);
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert_eq!(code(&output), 1, "{diagnostic}");
    assert!(
        diagnostic.contains("cannot inspect missing/.."),
        "{diagnostic}"
    );
    assert!(std::fs::read_dir(&d).unwrap().next().is_none());
    let _ = std::fs::remove_dir_all(&d);
}
