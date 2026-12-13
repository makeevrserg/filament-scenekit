use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Ruffle {
    pub amplitude: f64,
    pub waves: f64,
    pub phase: f64,
}
