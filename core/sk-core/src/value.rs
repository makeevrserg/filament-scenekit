use serde_json::Value as Json;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Bool(bool),
    Text(String),
    Vector(Vec<f64>),
}

impl Value {
    pub fn number(&self) -> f64 {
        match self {
            Value::Number(n) => *n,
            Value::Bool(b) => f64::from(u8::from(*b)),
            Value::Text(s) => s.parse().unwrap_or(0.0),
            Value::Vector(v) => v.first().copied().unwrap_or(0.0),
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Value::Number(n) => *n != 0.0 && !n.is_nan(),
            Value::Bool(b) => *b,
            Value::Text(s) => !s.is_empty(),
            Value::Vector(v) => !v.is_empty(),
        }
    }

    pub fn components(&self) -> Vec<f64> {
        match self {
            Value::Vector(v) => v.clone(),
            other => vec![other.number()],
        }
    }

    pub(crate) fn from_json(json: &Json) -> Option<Self> {
        match json {
            Json::Number(n) => n.as_f64().map(Value::Number),
            Json::Bool(b) => Some(Value::Bool(*b)),
            Json::String(s) => Some(Value::Text(s.clone())),
            Json::Array(items) => Some(Value::Vector(items.iter().map(|i| i.as_f64().unwrap_or(0.0)).collect())),
            Json::Object(map) => {
                let channel = |k: &str| map.get(k).and_then(Json::as_f64);
                let mut rgba: Vec<f64> = ["r", "g", "b", "a"].iter().map_while(|k| channel(k)).collect();
                if rgba.len() == 3 {
                    rgba.push(1.0);
                }
                (!rgba.is_empty()).then_some(Value::Vector(rgba))
            }
            Json::Null => None,
        }
    }

    pub(crate) fn loose_eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Text(a), Value::Text(b)) => a == b,
            (Value::Text(_), _) | (_, Value::Text(_)) => false,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (a, b) => a.number() == b.number(),
        }
    }
}
