use crate::manifest::model::DataRef;
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Accessor {
    pub component_type: String,
    pub element_type: String,
    pub count: u32,
    pub data: Option<DataRef>,
}
