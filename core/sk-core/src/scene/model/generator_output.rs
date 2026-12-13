use crate::scene::model::ModuleOutput;

#[derive(Debug, Clone, PartialEq)]
pub struct GeneratorOutput {
    pub id: String,
    pub node: String,
    pub modules: Vec<ModuleOutput>,
    pub revision: u64,
}
