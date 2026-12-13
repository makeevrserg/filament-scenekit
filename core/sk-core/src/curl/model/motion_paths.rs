use crate::math::model::Vec3;

pub(crate) struct MotionPaths<'a> {
    pub(crate) paths: &'a [Vec<Vec3>],
    pub(crate) is_changed: bool,
}
