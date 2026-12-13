use crate::material::model::Variant;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
    pub id: String,
    pub variants: Vec<Variant>,
    pub params: Value,
}
