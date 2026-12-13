use crate::math::model::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Plain {
    pub strength: f32,
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: f32,
}

impl Default for Plain {
    fn default() -> Self {
        Self {
            strength: 1.0,
            position: [0.0; 3],
            rotation: [0.0; 3],
            scale: 0.0,
        }
    }
}
