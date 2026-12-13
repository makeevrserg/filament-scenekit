use crate::deformer::model::Bend;
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DeformerParams {
    Bend(Bend),
    #[default]
    #[serde(other)]
    Unsupported,
}
