//! The system prompt of a Native chat turn (#3425). A Native turn sent the
//! tool list and no instructions, so a local model guessed entity names and
//! parameter shapes and spent its tool rounds on refusals. The prompt is
//! the shared MCP rules, the rules of the chat, and one short context of
//! the open document (units, model, operation, tool and profile names),
//! under a size cap because it rides on every request.
//!
//! Provenance: our own text over this repo's MCP tools and `get_job` shape;
//! no vendor material consulted.

use serde_json::{json, Value};

/// The most characters of the Native system prompt.
pub const NATIVE_SYSTEM_CAP: usize = 4_000;

/// The most names of one kind that the document context lists.
const NAMES_PER_LIST: usize = 20;

/// The rules of the chat, after the shared MCP rules.
pub const CHAT_RULES: &str = "\
Rules of this chat:
- add_operation and edit_operation take one flat \"params\" object: only the fields that list_operation_types lists for the kind. Never wrap them in the kind name.
- \"source\" is a string: \"stock\", or a model or profile name from the document context below. Use the names exactly as they are written there.
- To change an operation, use edit_operation. Do not delete it and add it again.
- Ask the user before you delete anything.
- When the request is done, answer in a few sentences.";

/// `label: a, b, c` for the names in `rows[key]` (by `name`), at most
/// [`NAMES_PER_LIST`] of them, or `None` when there is none.
fn names(job: &Value, key: &str, label: &str, kind: bool) -> Option<String> {
    let rows = job[key].as_array()?;
    let mut parts: Vec<String> = rows
        .iter()
        .take(NAMES_PER_LIST)
        .filter_map(|r| {
            let name = r["name"].as_str()?;
            Some(match r["kind"].as_str().filter(|_| kind) {
                Some(k) => format!("{name} ({k})"),
                None => name.to_owned(),
            })
        })
        .collect();
    if parts.is_empty() {
        return None;
    }
    if rows.len() > NAMES_PER_LIST {
        parts.push(format!("and {} more (see get_job)", rows.len() - NAMES_PER_LIST));
    }
    Some(format!("{label}: {}", parts.join(", ")))
}

/// One short context of the open document, from a `get_job` reply.
#[must_use]
pub fn document_line(job: &Value) -> String {
    let mut parts = vec![format!("units {}", job["units"].as_str().unwrap_or("mm"))];
    parts.extend(names(job, "models", "models", false));
    parts.extend(names(job, "profiles", "profiles", false));
    parts.extend(names(job, "tools", "tools", false));
    parts.extend(names(job, "operations", "operations", true));
    if parts.len() == 1 {
        parts.push("no models, tools or operations yet".to_owned());
    }
    format!("Document: {}.", parts.join("; "))
}

/// The longest start of `text` of at most `max` characters.
fn head(text: &str, max: usize) -> &str {
    match text.char_indices().nth(max) {
        Some((at, _)) => &text[..at],
        None => text,
    }
}

/// The system prompt of a Native turn, at most [`NATIVE_SYSTEM_CAP`]
/// characters: the shared rules, the chat rules, the document line.
#[must_use]
pub fn native_system(job: &Value) -> String {
    let text = format!("{}\n\n{CHAT_RULES}\n\n{}", super::catalog::RULES, document_line(job));
    head(&text, NATIVE_SYSTEM_CAP).to_owned()
}

/// The Native payload: the provider's tools and the system prompt.
#[must_use]
pub fn native_context(job: &Value, tools: Vec<Value>) -> Value {
    json!({ "tools": tools, "system": native_system(job) })
}
