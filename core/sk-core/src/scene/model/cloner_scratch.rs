use crate::math::model::Transform;
use crate::motion::model::MotionState;
use crate::scene::model::Instance;
use std::collections::HashMap;

#[derive(Clone)]
pub(crate) struct ClonerScratch {
    pub(crate) layout: Vec<Transform>,
    pub(crate) instances: Vec<Instance>,
    pub(crate) selection: Vec<usize>,
    pub(crate) motion: HashMap<usize, MotionState>,
}
