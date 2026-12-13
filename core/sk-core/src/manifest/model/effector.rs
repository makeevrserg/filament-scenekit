use crate::manifest::model::{EffectorParams, FieldRef};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Effector {
    pub id: String,
    pub params: EffectorParams,
    pub fields: Vec<FieldRef>,
    pub clamp_fields: bool,
}

impl Default for Effector {
    fn default() -> Self {
        Self {
            id: String::new(),
            params: EffectorParams::Unsupported,
            fields: Vec::new(),
            clamp_fields: true,
        }
    }
}
