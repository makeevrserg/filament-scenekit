use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Texture {
    pub source: Option<usize>,
}
