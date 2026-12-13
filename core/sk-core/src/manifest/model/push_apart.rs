use crate::math::model::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PushApart {
    pub strength: f32,
    pub distance: f32,
    pub point: Vec3,
    pub target: Option<String>,
}

impl Default for PushApart {
    fn default() -> Self {
        Self {
            strength: 1.0,
            distance: 0.5,
            point: [0.0; 3],
            target: None,
        }
    }
}
