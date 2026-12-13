use crate::timeline::model::{ChannelKey, Channels};
use std::collections::HashMap;

fn normalize_property(target: &str, property: &str) -> String {
    if !target.starts_with("/node/") {
        return property.trim_start_matches('/').to_string();
    }
    let (head, axis) = match property.split_once(['.', '/']) {
        Some((prefix, suffix)) => (prefix, Some(suffix)),
        None => (property, None),
    };
    let mapped_axis = axis.map(|token| match token {
        "x" | "0" => "0",
        "y" | "1" => "1",
        "z" | "2" => "2",
        other => other,
    });
    match mapped_axis {
        Some(suffix) => format!("{head}/{suffix}"),
        None => head.to_string(),
    }
}

pub(crate) fn build_empty_channels() -> Channels {
    Channels {
        keys: Vec::new(),
        index: HashMap::new(),
    }
}

impl Channels {
    pub(crate) fn register(&mut self, target: &str, property: &str) -> usize {
        let key = ChannelKey {
            target: target.trim_end_matches('/').to_string(),
            property: normalize_property(target, property),
        };
        if let Some(&slot) = self.index.get(&key) {
            return slot;
        }
        let slot = self.keys.len();
        self.keys.push(key.clone());
        self.index.insert(key, slot);
        slot
    }

    pub(crate) fn len(&self) -> usize {
        self.keys.len()
    }

    pub(crate) fn format_pointer(&self, index: usize) -> String {
        let key = &self.keys[index];
        format!("{}/{}", key.target, key.property)
    }
}
