use godot::builtin::VarDictionary;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ShaderNodeContext {
    pub(crate) id: String,
    pub(crate) variable: String,
    pub(crate) inputs: VarDictionary,
    pub(crate) links: VarDictionary,
}
