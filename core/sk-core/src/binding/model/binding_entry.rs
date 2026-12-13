use crate::value::model::Value;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BindingEntry {
    pub(crate) id: String,
    pub(crate) value: Value,
}
