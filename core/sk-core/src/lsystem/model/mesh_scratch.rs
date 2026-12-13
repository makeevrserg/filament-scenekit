use crate::lsystem::model::{CrossFrame, Sample};
use crate::math::model::Vec3;

#[derive(Debug, Clone)]
pub(crate) struct Scratch {
    pub(crate) samples: Vec<Sample>,
    pub(crate) axes: Vec<Vec3>,
    pub(crate) frames: Vec<CrossFrame>,
    pub(crate) face_normals: Vec<Vec3>,
}
