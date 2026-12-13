use crate::deformer::model::{BendMode, BendOrigin};
use crate::math::model::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Bend {
    pub size: Vec3,
    pub alignment: String,
    pub mode: BendMode,
    pub strength: f32,
    pub angle: f32,
    pub keep_length: bool,
    pub origin: BendOrigin,
}

impl Default for Bend {
    fn default() -> Self {
        Self {
            size: [1.0; 3],
            alignment: "posY".into(),
            mode: BendMode::Limited,
            strength: 0.0,
            angle: 0.0,
            keep_length: true,
            origin: BendOrigin::Bottom,
        }
    }
}
