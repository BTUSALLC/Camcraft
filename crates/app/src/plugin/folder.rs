//! A plugin package on disk: the read of a package folder (`plugin.json` and the component that it
//! names), and the install copy into the user plugins folder, all or nothing.
//! Provenance: CamCraft's plugin design (docs/decisions/plugins-3-app.md); the write-then-rename pattern
//! of `machine::store::write_atomic` (from the `std::fs::rename` documentation).

use std::io::Write;
use std::path::{Path, PathBuf};

use camcraft_plugin::{MAX_COMPONENT_BYTES, MAX_MANIFEST_BYTES, Package, is_plugin_id};

use super::refusal;

/// The manifest file of a package folder.
pub(crate) const MANIFEST: &str = "plugin.json";

/// Reads the package in `dir`: `plugin.json` and the component that its `runtime.module` names. Refuses a
/// folder or a file that is a symbolic link, a missing file, and a file over its size limit. The bytes
/// that are read are the bytes that are hashed, installed and run.
pub(crate) fn read_package(dir: &Path) -> Result<Package, String> {
    let meta = std::fs::symlink_metadata(dir).map_err(|e| format!("cannot read the plugin folder {}: {e}", dir.display()))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(format!("{} is not a plugin folder (a folder, not a link, with a {MANIFEST})", dir.display()));
    }
    let manifest = read_limited(&dir.join(MANIFEST), MAX_MANIFEST_BYTES)?;
    // The manifest names the component: parse it once for the name; `Package::new` parses it again.
    let module = camcraft_plugin::parse_manifest(&manifest).map_err(refusal)?.runtime.module;
    let component = read_limited(&dir.join(&module), MAX_COMPONENT_BYTES)?;
    Package::new(manifest, component).map_err(refusal)
}

/// The bytes of a plain file of at most `max` bytes. A link, a folder or a larger file is refused.
fn read_limited(path: &Path, max: u64) -> Result<Vec<u8>, String> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(format!("{} must be a plain file, not a link or a folder", path.display()));
    }
    if meta.len() > max {
        return Err(format!("{} has {} bytes; the limit is {max}", path.display(), meta.len()));
    }
    std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// The names in `dir` other than `plugin.json` and the component, sorted: the install does not copy them.
pub(crate) fn left_out(dir: &Path, module: &str) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n != MANIFEST && n != module)
        .collect();
    names.sort();
    names
}

/// The installed folder of the plugin `id` in `root`. Refuses an id that is not a plain plugin id, so
/// that the id can never name a path outside `root`.
pub(crate) fn installed_dir(root: &Path, id: &str) -> Result<PathBuf, String> {
    if !is_plugin_id(id) {
        return Err(format!(
            "`{id}` is not a plugin id (1 to 64 lowercase letters, digits and hyphens, no hyphen at the start or end)"
        ));
    }
    Ok(root.join(id))
}

/// Writes the two files of `package` into `<root>/<id>/`: first into a hidden staging folder beside it,
/// each file flushed, then one rename. A failure removes the staging folder, and no half package is
/// left. Refuses an id that is installed already.
pub(crate) fn install_copy(root: &Path, package: &Package) -> Result<PathBuf, String> {
    let id = &package.manifest.id;
    let target = installed_dir(root, id)?;
    if std::fs::symlink_metadata(&target).is_ok() {
        return Err(format!("the plugin `{id}` is installed already; remove it first, then install it again"));
    }
    std::fs::create_dir_all(root).map_err(|e| format!("cannot make the plugins folder {}: {e}", root.display()))?;
    let staging = root.join(format!(".install-{id}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    let wrote = (|| -> std::io::Result<()> {
        std::fs::create_dir(&staging)?;
        write_synced(&staging.join(MANIFEST), package.manifest_bytes())?;
        write_synced(&staging.join(&package.manifest.runtime.module), package.component_bytes())?;
        std::fs::rename(&staging, &target)
    })();
    match wrote {
        Ok(()) => Ok(target),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&staging);
            Err(format!("the plugin `{id}` was not installed: {e}"))
        }
    }
}

fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}
