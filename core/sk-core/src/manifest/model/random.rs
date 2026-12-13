use crate::manifest::model::{Plain, RandomNoise};
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Random {
    #[serde(flatten)]
    pub plain: Plain,
    pub noise: RandomNoise,
}
