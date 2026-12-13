use crate::value::model::Value;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropertyRef<'a> {
    pub channel: usize,
    pub pointer: &'a str,
    pub value: &'a Value,
}
