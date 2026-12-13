use crate::lsystem::model::Recipe;
use crate::manifest::model::ClonerDef;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Generator {
    pub id: String,
    pub kind: String,
    pub cloner: Option<ClonerDef>,
    #[serde(flatten)]
    pub lsystem: Recipe,
}
