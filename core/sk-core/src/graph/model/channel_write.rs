use crate::value::model::Value;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChannelWrite {
    pub(crate) channel: usize,
    pub(crate) value: Value,
}
