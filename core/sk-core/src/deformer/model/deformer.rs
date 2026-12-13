use crate::deformer::model::DeformerParams;
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Deformer {
    pub id: String,
    pub enabled: bool,
    pub params: DeformerParams,
}
