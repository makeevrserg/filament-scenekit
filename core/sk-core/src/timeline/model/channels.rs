use crate::timeline::model::ChannelKey;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Channels {
    pub(crate) keys: Vec<ChannelKey>,
    pub(crate) index: HashMap<ChannelKey, usize>,
}
