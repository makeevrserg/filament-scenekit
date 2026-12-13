use crate::graph::model::{ReadValue, Ty};
use serde_json::Value;

pub(crate) fn find_f64(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::Bool(flag) => Some(f64::from(u8::from(*flag))),
        _ => None,
    }
}

pub(crate) fn find_vec(value: &Value, count: usize) -> Option<Vec<f64>> {
    match value {
        Value::Array(items) => {
            let values: Vec<f64> = items.iter().filter_map(find_f64).collect();
            (values.len() >= count).then(|| values[..count].to_vec())
        }
        Value::Object(map) => {
            let keys = ["r", "g", "b", "a"];
            let mut values = Vec::new();
            for key in keys.iter().take(count) {
                match map.get(*key).and_then(find_f64) {
                    Some(component) => values.push(component),
                    None if *key == "a" => values.push(1.0),
                    None => return None,
                }
            }
            Some(values)
        }
        _ => None,
    }
}

pub(crate) fn read_value(value: Option<&Value>, ty: Ty, assumed: &[f64]) -> ReadValue {
    let parsed = value.and_then(|entry| {
        if ty == Ty::F {
            find_f64(entry).map(|scalar| vec![scalar])
        } else {
            find_vec(entry, ty.count_components())
        }
    });
    match parsed {
        Some(values) => ReadValue {
            values,
            assumed: false,
        },
        None => ReadValue {
            values: assumed.to_vec(),
            assumed: true,
        },
    }
}
