use crate::material::model::{Material, Shader};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub shaders: Vec<Shader>,
    pub materials: Vec<Material>,
    pub warnings: Vec<String>,
}
