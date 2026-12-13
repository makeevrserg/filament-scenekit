use crate::value::model::Value;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropertyUpdate<'a> {
    pub index: usize,
    pub value: &'a Value,
}
