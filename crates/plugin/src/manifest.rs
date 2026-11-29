//! `plugin.json`: the manifest types and the strict parse. Unknown fields are refused, and each refusal
//! names its field.
//! Provenance: CamCraft's plugin design (docs/decisions/plugins-1-types.md), which mirrors the manifest of
//! SolidCraft's published plugin documentation (MIT OR Apache-2.0); written fresh.

use serde_json::Value;

use crate::entry::parse_entries;
use crate::fields::{Fields, slug};
use crate::version::check_capability;
use crate::{Capability, Entry, EntryKind, Limit, Limits, MAX_MANIFEST_BYTES, PluginError, Version};

/// The most capabilities that one manifest can list.
pub const MAX_CAPABILITIES: usize = 16;

/// A parsed `plugin.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct Manifest {
    /// 1..=64 lowercase letters, digits and hyphens. The package folder has this name.
    pub id: String,
    pub name: String,
    pub version: Version,
    pub description: String,
    /// The oldest CamCraft version that can run the plugin.
    pub min_host_version: Version,
    pub capabilities: Vec<Capability>,
    pub runtime: Runtime,
}

/// The `runtime` block: the component, its entries, its limits and its permissions.
#[derive(Debug, Clone, PartialEq)]
pub struct Runtime {
    /// The file name of the component in the package folder, for example `importer.wasm`.
    pub module: String,
    pub entries: Vec<Entry>,
    pub limits: Limits,
    pub permissions: Permissions,
}

/// What the plugin asks to be given. There is no network permission: `net` can only be false.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Permissions {
    /// Read the files next to the chosen input file (for example the textures of a mesh).
    pub input_folder: bool,
}

impl Manifest {
    /// The kind of all entries. The parse makes sure that there is one kind.
    pub fn kind(&self) -> EntryKind {
        self.runtime.entries.first().map_or(EntryKind::Importer, |e| e.kind)
    }

    /// The entry with this name.
    pub fn entry(&self, name: &str) -> Option<&Entry> {
        self.runtime.entries.iter().find(|e| e.name == name)
    }

    /// Refuses a plugin that needs a newer CamCraft than `host`.
    pub fn check_host(&self, host: Version) -> Result<(), PluginError> {
        if self.min_host_version > host {
            return Err(PluginError::Unsupported(format!(
                "the plugin needs CamCraft {} or newer, and this is CamCraft {host}",
                self.min_host_version
            )));
        }
        Ok(())
    }
}

const TOP_FIELDS: [&str; 7] = ["id", "name", "version", "description", "min_host_version", "capabilities", "runtime"];
const RUNTIME_FIELDS: [&str; 4] = ["module", "entries", "limits", "permissions"];
const PERMISSION_FIELDS: [&str; 2] = ["net", "input_folder"];

/// Parses `plugin.json`. Refuses a file over 64 KiB, a file that is not a JSON object, an unknown
/// field, a wrong value, an entry kind other than `importer`, a network permission, a limit over
/// its ceiling and a capability that this host does not have.
pub fn parse_manifest(bytes: &[u8]) -> Result<Manifest, PluginError> {
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(PluginError::LimitExceeded { limit: Limit::ManifestSize, allowed: MAX_MANIFEST_BYTES });
    }
    let root: Value = serde_json::from_slice(bytes)
        .map_err(|e| PluginError::manifest("plugin.json", format!("is not JSON: {e}")))?;
    let object = root.as_object().ok_or_else(|| PluginError::manifest("plugin.json", "must be a JSON object"))?;
    let top = Fields::new(object, "", &TOP_FIELDS)?;
    let id = slug(top.required("id")?, "id", 64)?;
    let name = top.text("name", 80)?;
    let version = version_field(&top, "version")?;
    let description = top.opt_text("description", 240)?;
    let min_host_version = version_field(&top, "min_host_version")?;
    let capabilities = capabilities(&top)?;
    let runtime = runtime(&top)?;
    let manifest = Manifest { id, name, version, description, min_host_version, capabilities, runtime };
    let kind = manifest.kind().name();
    if !manifest.capabilities.iter().any(|c| c.name == kind) {
        return Err(PluginError::manifest("capabilities", format!("an {kind} plugin must list the `{kind}` capability")));
    }
    Ok(manifest)
}

fn version_field(top: &Fields<'_>, key: &str) -> Result<Version, PluginError> {
    let text = top.text(key, 32)?;
    Version::parse(&text)
        .ok_or_else(|| PluginError::manifest(top.path(key), "must be major.minor.patch, for example 1.0.0"))
}

fn capabilities(top: &Fields<'_>) -> Result<Vec<Capability>, PluginError> {
    let items = top.array("capabilities", MAX_CAPABILITIES)?;
    let mut out: Vec<Capability> = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let path = format!("capabilities[{i}]");
        let capability = item
            .as_str()
            .and_then(Capability::parse)
            .ok_or_else(|| PluginError::manifest(&path, "must be name@major.minor, for example importer@0.1"))?;
        if out.iter().any(|c| c.name == capability.name) {
            return Err(PluginError::manifest(&path, format!("`{}` is listed two times", capability.name)));
        }
        check_capability(&capability)?;
        out.push(capability);
    }
    Ok(out)
}

fn runtime(top: &Fields<'_>) -> Result<Runtime, PluginError> {
    let object = top
        .required("runtime")?
        .as_object()
        .ok_or_else(|| PluginError::manifest("runtime", "must be an object"))?;
    let runtime = Fields::new(object, "runtime", &RUNTIME_FIELDS)?;
    let module = module(&runtime)?;
    let entries = parse_entries(&runtime)?;
    let kind = entries.first().map_or(EntryKind::Importer, |e| e.kind);
    let limits = Limits::parse(runtime.get("limits"), kind)?;
    let mut permissions = Permissions::default();
    if let Some(asked) = runtime.opt_object("permissions", &PERMISSION_FIELDS)? {
        if asked.opt_bool("net")? == Some(true) {
            return Err(PluginError::manifest(asked.path("net"), "a plugin never gets network access"));
        }
        permissions.input_folder = asked.opt_bool("input_folder")?.unwrap_or(false);
    }
    Ok(Runtime { module, entries, limits, permissions })
}

/// One lowercase `.wasm` file name: letters, digits, `_` and `-`, no folder part.
fn module(runtime: &Fields<'_>) -> Result<String, PluginError> {
    let path = runtime.path("module");
    let text = runtime
        .required("module")?
        .as_str()
        .ok_or_else(|| PluginError::manifest(&path, "must be a string"))?;
    let stem = text.strip_suffix(".wasm").unwrap_or("");
    let ok = !stem.is_empty()
        && text.len() <= 64
        && stem.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if !ok {
        return Err(PluginError::manifest(
            path,
            "must be one lowercase file name that ends in .wasm, with no folder part",
        ));
    }
    Ok(text.to_string())
}
