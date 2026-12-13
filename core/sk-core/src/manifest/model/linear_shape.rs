use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LinearShape {
    pub length: f32,
    pub axis: Axis,
}

impl Default for LinearShape {
    fn default() -> Self {
        Self {
            length: 1.0,
            axis: Axis::X,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Axis {
    #[default]
    X,
    Y,
    Z,
}
