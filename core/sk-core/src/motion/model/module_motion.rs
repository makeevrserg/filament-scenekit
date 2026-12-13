#[derive(Debug, Clone, PartialEq)]
pub struct ModuleMotion {
    pub table: Vec<f32>,
    pub width: u32,
    pub rows: usize,
    pub table_revision: u64,
    pub uniforms: Vec<[f32; 4]>,
}
