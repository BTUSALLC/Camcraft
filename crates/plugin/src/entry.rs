//! One entry of a plugin (`runtime.entries[i]`): its kind, file extensions, label, input schema and slots,
//! and the check of the input schema against the subset that the host can draw as a dialog.
//! Provenance: CamCraft's plugin design (docs/decisions/plugins-1-types.md); the schema keywords are from
//! JSON Schema 2020-12 (json-schema.org, Validation vocabulary), only a small subset.

use serde_json::{Map, Value};

use crate::PluginError;
use crate::fields::{Fields, slug};

/// The most entries in one plugin.
pub const MAX_ENTRIES: usize = 32;
/// The most file extensions of one entry.
pub const MAX_EXTENSIONS: usize = 32;
/// The most slots of one entry.
pub const MAX_SLOTS: usize = 16;
/// The most properties in a drawable input schema.
pub const MAX_SCHEMA_PROPERTIES: usize = 64;

/// What an entry does. Version 1 runs importers only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryKind {
    /// Reads a file that the user chose and gives a mesh.
    Importer,
}

impl EntryKind {
    pub fn name(self) -> &'static str {
        match self {
            EntryKind::Importer => "importer",
        }
    }
}

/// Can the host draw the entry's input schema as a dialog?
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Drawable {
    Yes,
    /// The schema is kept, but the host cannot draw it. The text says why.
    No(String),
}

/// One entry of the manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub kind: EntryKind,
    /// File extensions, lowercase, without the dot (`off`, `ply`).
    pub extensions: Vec<String>,
    pub label: String,
    /// The JSON Schema of the parameters, as the manifest gives it.
    pub input_schema: Value,
    pub drawable: Drawable,
    /// Where the entry shows in the user interface. Kept as given; the UI reads them.
    pub slots: Vec<Value>,
}

const ENTRY_FIELDS: [&str; 6] = ["name", "kind", "extensions", "label", "input_schema", "slots"];

/// Reads `runtime.entries`: 1..=32 entries with distinct names, all of one kind.
pub(crate) fn parse_entries(runtime: &Fields<'_>) -> Result<Vec<Entry>, PluginError> {
    let items = runtime.array("entries", MAX_ENTRIES)?;
    let mut entries: Vec<Entry> = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let at = format!("{}[{i}]", runtime.path("entries"));
        let entry = parse_entry(item, &at)?;
        if entries.iter().any(|e| e.name == entry.name) {
            return Err(PluginError::manifest(format!("{at}.name"), format!("`{}` is used two times", entry.name)));
        }
        if let Some(first) = entries.first()
            && first.kind != entry.kind
        {
            return Err(PluginError::manifest(format!("{at}.kind"), "all entries of one plugin must have the same kind"));
        }
        entries.push(entry);
    }
    Ok(entries)
}

fn parse_entry(value: &Value, at: &str) -> Result<Entry, PluginError> {
    let object = value.as_object().ok_or_else(|| PluginError::manifest(at, "must be an object"))?;
    let fields = Fields::new(object, at, &ENTRY_FIELDS)?;
    let name = slug(fields.required("name")?, &fields.path("name"), 64)?;
    let kind = parse_kind(fields.required("kind")?, &fields.path("kind"))?;
    let extensions = parse_extensions(&fields)?;
    let label = fields.text("label", 80)?;
    let input_schema = match fields.get("input_schema") {
        None => serde_json::json!({ "type": "object", "properties": {} }),
        Some(schema @ Value::Object(_)) => schema.clone(),
        Some(_) => return Err(PluginError::manifest(fields.path("input_schema"), "must be a JSON object")),
    };
    let drawable = drawable(&input_schema);
    let slots = match fields.get("slots") {
        None => Vec::new(),
        Some(Value::Array(slots)) if slots.len() <= MAX_SLOTS && slots.iter().all(Value::is_object) => slots.clone(),
        Some(_) => {
            return Err(PluginError::manifest(
                fields.path("slots"),
                format!("must be an array of at most {MAX_SLOTS} objects"),
            ));
        }
    };
    Ok(Entry { name, kind, extensions, label, input_schema, drawable, slots })
}

fn parse_kind(value: &Value, path: &str) -> Result<EntryKind, PluginError> {
    let kind = value.as_str().ok_or_else(|| PluginError::manifest(path, "must be a string"))?;
    match kind {
        "importer" => Ok(EntryKind::Importer),
        other => Err(PluginError::manifest(
            path,
            format!("`{other}` is not a kind that this CamCraft runs; the only kind is `importer`"),
        )),
    }
}

fn parse_extensions(fields: &Fields<'_>) -> Result<Vec<String>, PluginError> {
    let items = fields.array("extensions", MAX_EXTENSIONS)?;
    let mut out: Vec<String> = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let path = format!("{}[{i}]", fields.path("extensions"));
        let text = item.as_str().ok_or_else(|| PluginError::manifest(&path, "must be a string"))?;
        if text.starts_with('.') {
            return Err(PluginError::manifest(&path, "write the extension without the dot"));
        }
        let ok = !text.is_empty()
            && text.len() <= 16
            && text.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
        if !ok {
            return Err(PluginError::manifest(&path, "must be 1 to 16 lowercase letters and digits"));
        }
        if out.iter().any(|e| e == text) {
            return Err(PluginError::manifest(&path, format!("`{text}` is used two times")));
        }
        out.push(text.to_string());
    }
    Ok(out)
}

/// The schema subset that a dialog can show: `type: object` with `properties` of the kinds boolean,
/// integer, number, string, or a string `enum`. Anything else is kept and flagged.
pub fn drawable(schema: &Value) -> Drawable {
    match check_schema(schema) {
        Ok(()) => Drawable::Yes,
        Err(why) => Drawable::No(why),
    }
}

const TOP_KEYS: [&str; 5] = ["type", "properties", "required", "title", "description"];
const PROPERTY_KEYS: [&str; 7] = ["type", "enum", "title", "description", "default", "minimum", "maximum"];

fn check_schema(schema: &Value) -> Result<(), String> {
    let top = schema.as_object().ok_or("the schema is not an object")?;
    if let Some(key) = top.keys().find(|k| !TOP_KEYS.contains(&k.as_str())) {
        return Err(format!("the keyword `{key}` is not drawn"));
    }
    if top.get("type").and_then(Value::as_str) != Some("object") {
        return Err("the schema must have `type: object`".into());
    }
    let empty = Map::new();
    let properties = match top.get("properties") {
        None => &empty,
        Some(Value::Object(p)) => p,
        Some(_) => return Err("`properties` is not an object".into()),
    };
    if properties.len() > MAX_SCHEMA_PROPERTIES {
        return Err(format!("more than {MAX_SCHEMA_PROPERTIES} properties"));
    }
    for (name, property) in properties {
        check_property(property).map_err(|why| format!("property `{name}`: {why}"))?;
    }
    if let Some(required) = top.get("required") {
        let names = required.as_array().ok_or("`required` is not an array")?;
        for name in names {
            let name = name.as_str().ok_or("`required` has an item that is not a string")?;
            if !properties.contains_key(name) {
                return Err(format!("`required` names `{name}`, which is not a property"));
            }
        }
    }
    Ok(())
}

fn check_property(property: &Value) -> Result<(), String> {
    let object = property.as_object().ok_or("not an object")?;
    if let Some(key) = object.keys().find(|k| !PROPERTY_KEYS.contains(&k.as_str())) {
        return Err(format!("the keyword `{key}` is not drawn"));
    }
    if let Some(choices) = object.get("enum") {
        let choices = choices.as_array().ok_or("`enum` is not an array")?;
        if choices.is_empty() || !choices.iter().all(Value::is_string) {
            return Err("`enum` must be a list of one or more strings".into());
        }
        return match object.get("type").map(Value::as_str) {
            None | Some(Some("string")) => Ok(()),
            Some(_) => Err("an `enum` must have `type: string` or no type".into()),
        };
    }
    match object.get("type").and_then(Value::as_str) {
        Some("boolean" | "integer" | "number" | "string") => Ok(()),
        Some(other) => Err(format!("the type `{other}` is not drawn")),
        None => Err("there is no `type`".into()),
    }
}

