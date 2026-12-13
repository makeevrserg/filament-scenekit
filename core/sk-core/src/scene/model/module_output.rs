use crate::motion::model::ModuleMotion;

#[derive(Debug, Clone, PartialEq)]
pub struct ModuleOutput {
    pub symbol: String,
    pub datablock: String,
    pub transforms: Vec<[f32; 16]>,
    pub motion: Option<ModuleMotion>,
    pub(crate) scale_slot: Option<usize>,
}
