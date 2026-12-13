use crate::manifest::model::{Remap, Shape};
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Field {
    pub id: String,
    pub shape: Shape,
    pub remap: Remap,
    pub clip_to_shape: bool,
}
