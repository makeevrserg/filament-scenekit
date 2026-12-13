use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BendMode {
    #[default]
    Limited,
    Unlimited,
    WithinBox,
}
