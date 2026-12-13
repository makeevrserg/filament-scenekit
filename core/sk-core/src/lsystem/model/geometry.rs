use crate::lsystem::model::Group;

#[derive(Debug, Clone, PartialEq)]
pub struct Geometry {
    pub lines: bool,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub flow: Vec<f32>,
    pub indices: Vec<u32>,
    pub groups: Vec<Group>,
}
