use crate::manifest::model::{Grid, Radial};
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(tag = "mode", rename_all = "camelCase")]
pub enum Distribution {
    Grid(Grid),
    Radial(Radial),
    Modules(ModulesDistribution),
    #[default]
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ModulesDistribution {
    pub generator: String,
    pub symbols: Vec<String>,
    pub count: u32,
    pub seed: u64,
}
