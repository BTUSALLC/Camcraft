//! The machine and post views of the work spindles (#4599 part a).
//!
//! Provenance: clean-room mirror of `Machine::work_spindles` for the post scripts, specced in
//! docs/decisions/4599-sub-spindle.md 4.1.

use crate::machine::Machine;
use serde_json::{Map, Value, json};

/// Puts `workSpindles` on the mirror when the machine has any.
pub(super) fn mirror(m: &Machine, out: &mut Map<String, Value>) {
    if !m.work_spindles.is_empty() {
        out.insert("workSpindles".to_owned(), props_of(m));
    }
}

fn props_of(m: &Machine) -> Value {
    Value::Array(
        m.work_spindles
            .iter()
            .map(|w| {
                json!({
                    "id": w.id,
                    "min": w.min_speed,
                    "max": w.max_speed,
                    "power": w.power,
                    "zAxis": w.z_axis,
                    "cAxis": w.c_axis,
                    "zSense": w.z_sense.map(|z| z.word()),
                })
            })
            .collect(),
    )
}

/// `machine.workSpindles` for the script: the mirror's list, or `[]` when the input states none.
pub(super) fn script_props(m: &Value, props: &mut Value) {
    let list = m.get("workSpindles").filter(|v| v.is_array()).cloned().unwrap_or_else(|| json!([]));
    if let Some(o) = props.as_object_mut() {
        o.insert("workSpindles".to_owned(), list);
    }
}
