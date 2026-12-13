use crate::math::model::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Attract {
    pub strength: f32,
    pub point: Vec3,
    pub target: Option<String>,
    pub spread: f32,
}

impl Default for Attract {
    fn default() -> Self {
        Self {
            strength: 1.0,
            point: [0.0; 3],
            target: None,
            spread: 0.0,
        }
    }
}
