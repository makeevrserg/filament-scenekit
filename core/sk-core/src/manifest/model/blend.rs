use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Blend {
    #[default]
    Normal,
    Add,
    Subtract,
    Multiply,
    Max,
    Min,
    #[serde(other)]
    Unsupported,
}
