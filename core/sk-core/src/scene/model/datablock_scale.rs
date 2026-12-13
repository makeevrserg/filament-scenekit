use crate::math::model::Vec3;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DatablockScale {
    pub(crate) datablock: String,
    pub(crate) scale: Vec3,
}
