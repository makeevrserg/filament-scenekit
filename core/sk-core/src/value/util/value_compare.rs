use crate::value::model::Value;

pub(crate) fn is_loosely_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Text(left_text), Value::Text(right_text)) => left_text == right_text,
        (Value::Text(_), _) | (_, Value::Text(_)) => false,
        (Value::Bool(left_flag), Value::Bool(right_flag)) => left_flag == right_flag,
        (left_value, right_value) => left_value.to_number() == right_value.to_number(),
    }
}
