use crate::math::model::Mat4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SourceMesh<'a> {
    pub(crate) datablock: &'a str,
    pub(crate) orientation: Mat4,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MeshTraversal {
    pub(crate) node: usize,
    pub(crate) matrix: Mat4,
}
