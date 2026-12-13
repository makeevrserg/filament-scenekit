use crate::value::model::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct NamedBinding {
    pub id: String,
    pub value: Value,
}
