use crate::math::model::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Grid {
    pub count: [u32; 3],
    pub size: Vec3,
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            count: [1; 3],
            size: [0.0; 3],
        }
    }
}
