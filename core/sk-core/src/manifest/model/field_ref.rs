use crate::manifest::model::Blend;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FieldRef {
    pub node: String,
    pub enabled: bool,
    pub opacity: f32,
    pub blend: Blend,
    pub value: bool,
}

impl Default for FieldRef {
    fn default() -> Self {
        Self {
            node: String::new(),
            enabled: true,
            opacity: 1.0,
            blend: Blend::Normal,
            value: true,
        }
    }
}
