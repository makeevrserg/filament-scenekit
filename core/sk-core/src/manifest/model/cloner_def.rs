use crate::manifest::model::{Distribution, EffectorRef};
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClonerDef {
    pub sources: Vec<String>,
    pub select: Select,
    pub seed: u64,
    pub distribution: Distribution,
    pub effectors: Vec<EffectorRef>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Select {
    #[default]
    Iterate,
    Random,
    #[serde(other)]
    Unsupported,
}
