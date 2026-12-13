use crate::value::model::Value;
use serde_json::Value as Json;

pub(crate) fn find_value_from_json(json: &Json) -> Option<Value> {
    match json {
        Json::Number(number) => number.as_f64().map(Value::Number),
        Json::Bool(flag) => Some(Value::Bool(*flag)),
        Json::String(text) => Some(Value::Text(text.clone())),
        Json::Array(items) => Some(Value::Vector(
            items
                .iter()
                .map(|item| item.as_f64().unwrap_or(0.0))
                .collect(),
        )),
        Json::Object(map) => {
            let mut rgba: Vec<f64> = ["r", "g", "b", "a"]
                .iter()
                .map_while(|channel| map.get(*channel).and_then(Json::as_f64))
                .collect();
            if rgba.len() == 3 {
                rgba.push(1.0);
            }
            (!rgba.is_empty()).then_some(Value::Vector(rgba))
        }
        Json::Null => None,
    }
}
