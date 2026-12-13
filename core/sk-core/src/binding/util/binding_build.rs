use crate::binding::model::Bindings;
use crate::manifest::model::{BindingDef, TypedValue};
use crate::value::model::Value;
use crate::value::util::find_value_from_json;
use std::collections::{HashMap, HashSet};

pub(crate) fn find_typed_value(value: &TypedValue) -> Option<Value> {
    find_value_from_json(&value.value)
}

pub(crate) fn build_bindings(defs: &[BindingDef]) -> Bindings {
    let mut values = HashMap::new();
    let mut kinds = HashMap::new();
    for def in defs {
        kinds.insert(def.id.clone(), def.kind.clone());
        let fallback = match def.kind.as_str() {
            "bool" | "trigger" => Value::Bool(false),
            "enum" | "string" | "text" => {
                Value::Text(def.options.first().cloned().unwrap_or_default())
            }
            _ => Value::Number(0.0),
        };
        let value = find_typed_value(&def.default).unwrap_or(fallback);
        values.insert(def.id.clone(), value);
    }
    Bindings {
        order: defs.iter().map(|def| def.id.clone()).collect(),
        kinds,
        defaults: values.clone(),
        values,
        queued: Vec::new(),
        pending: HashSet::new(),
        fired: HashSet::new(),
    }
}
