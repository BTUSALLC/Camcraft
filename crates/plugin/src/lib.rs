//! camcraft-plugin - the types of CamCraft's WebAssembly plugin packages, with no runtime: the
//! `plugin.json` manifest and its strict parse, capabilities, run limits, the approval hash and grant
//! record, the one error type, and the `camcraft:plugin` WIT file that a plugin component is built against.
//! Nothing here runs plugin code or touches a CamCraft document; `camcraft-plugin-wasm` runs a package.
//! Provenance: CamCraft's plugin design (docs/decisions/plugins-1-types.md), which mirrors the design of
//! SolidCraft's published plugin system (MIT OR Apache-2.0); all code here is written fresh.

mod approval;
mod entry;
mod error;
mod fields;
mod limits;
mod manifest;
mod version;

pub use approval::{Effective, Grant, LimitGrant, Package, approval_hash};
pub use entry::{Drawable, Entry, EntryKind, MAX_ENTRIES, MAX_EXTENSIONS, MAX_SCHEMA_PROPERTIES, MAX_SLOTS, drawable};
pub use error::{Limit, PluginError};
pub use limits::{MAX_CHUNK_BYTES, MAX_COMPONENT_BYTES, MAX_JSON_BYTES, MAX_MANIFEST_BYTES, MAX_NOTES, Limits};
pub use manifest::{MAX_CAPABILITIES, Manifest, Permissions, Runtime, parse_manifest};
pub use version::{Capability, HOST_CAPABILITIES, Version, check_capability};

/// The WIT text of the `camcraft:plugin` package.
pub const WIT: &str = include_str!("../wit/plugin.wit");
/// The WIT package and its version.
pub const WIT_PACKAGE: &str = "camcraft:plugin@0.1.0";
/// The interfaces that a component of the `importer-plugin` world may import. No other import is linked.
pub const IMPORTER_IMPORTS: [&str; 4] = [
    "camcraft:plugin/types@0.1.0",
    "camcraft:plugin/log@0.1.0",
    "camcraft:plugin/control@0.1.0",
    "camcraft:plugin/source@0.1.0",
];
/// The interface that a component of the `importer-plugin` world exports.
pub const IMPORTER_EXPORT: &str = "camcraft:plugin/importer@0.1.0";
