use crate::manifest::model::{Accessor, DataRef};
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Primitive {
    pub topology: String,
    pub material: Option<String>,
    pub attributes: Vec<Attribute>,
    pub indices: Option<Accessor>,
    pub baked: Option<DataRef>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Attribute {
    pub semantic: Semantic,
    #[serde(flatten)]
    pub accessor: Accessor,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Semantic {
    pub kind: String,
    pub set: u32,
}
