use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EffectorRef {
    pub node: String,
    pub enabled: bool,
}

impl Default for EffectorRef {
    fn default() -> Self {
        Self {
            node: String::new(),
            enabled: true,
        }
    }
}
