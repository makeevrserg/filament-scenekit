use crate::value::model::Value;

impl Value {
    pub(crate) fn to_number(&self) -> f64 {
        match self {
            Value::Number(number) => *number,
            Value::Bool(flag) => f64::from(u8::from(*flag)),
            Value::Text(text) => text.parse().unwrap_or(0.0),
            Value::Vector(items) => items.first().copied().unwrap_or(0.0),
        }
    }

    pub(crate) fn is_truthy(&self) -> bool {
        match self {
            Value::Number(number) => *number != 0.0 && !number.is_nan(),
            Value::Bool(flag) => *flag,
            Value::Text(text) => !text.is_empty(),
            Value::Vector(items) => !items.is_empty(),
        }
    }

    pub fn to_components(&self) -> Vec<f64> {
        match self {
            Value::Vector(items) => items.clone(),
            other => vec![other.to_number()],
        }
    }
}
