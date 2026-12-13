use crate::value::model::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct PropertyValue {
    pub channel: usize,
    pub pointer: String,
    pub value: Value,
}
