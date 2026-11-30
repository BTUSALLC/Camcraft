//! The file formats that an importer plugin can give as its result through `model.write`: the formats that
//! CamCraft's own import path reads. An importer entry lists them in its manifest (`formats`), so that the
//! install review shows what the plugin gives before any of its code runs.
//! Provenance: CamCraft's plugin design (docs/decisions/plugins-1-types.md); the format names are the
//! file extensions of CamCraft's import path (crates/app/src/geometry/import).

use std::fmt;

/// One result format of an importer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ModelFormat {
    /// STL, binary or ASCII.
    Stl,
    /// Wavefront OBJ.
    Obj,
    /// STEP (ISO 10303-21).
    Step,
    /// A SolidCraft design file.
    Sc,
}

impl ModelFormat {
    /// Each format, in the order that a refusal lists them.
    pub const ALL: [ModelFormat; 4] = [ModelFormat::Stl, ModelFormat::Obj, ModelFormat::Step, ModelFormat::Sc];

    /// The name in the manifest.
    pub fn name(self) -> &'static str {
        match self {
            ModelFormat::Stl => "stl",
            ModelFormat::Obj => "obj",
            ModelFormat::Step => "step",
            ModelFormat::Sc => "sc",
        }
    }

    /// The format with this manifest name. Only the exact lowercase names.
    pub fn parse(name: &str) -> Option<ModelFormat> {
        ModelFormat::ALL.into_iter().find(|f| f.name() == name)
    }

    /// The names of all formats, for a refusal: `stl, obj, step, sc`.
    pub fn names() -> String {
        ModelFormat::ALL.map(ModelFormat::name).join(", ")
    }
}

impl fmt::Display for ModelFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
