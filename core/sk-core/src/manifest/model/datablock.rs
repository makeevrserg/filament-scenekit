use crate::manifest::model::{Primitive, Procedural};
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Datablock {
    pub uid: String,
    pub name: String,
    pub procedural: Option<Procedural>,
    pub provenance: Option<Provenance>,
    pub primitives: Vec<Primitive>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Provenance {
    pub source_asset_id: String,
    pub source_node: String,
}
