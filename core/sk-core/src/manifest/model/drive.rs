use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Drive {
    Manual,
    #[default]
    #[serde(other)]
    Auto,
}
