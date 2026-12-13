use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DataRef {
    pub uri: String,
    pub byte_offset: u32,
    pub byte_length: Option<u32>,
}
