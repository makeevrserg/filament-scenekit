use crate::manifest::model::TypedValue;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BindingDef {
    pub id: String,
    pub kind: String,
    pub default: TypedValue,
    pub options: Vec<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}
