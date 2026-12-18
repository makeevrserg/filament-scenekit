use godot::builtin::{GString, VarArray, VarDictionary};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ManifestSceneParts {
    pub(crate) bindings: VarArray,
    pub(crate) events: VarArray,
    pub(crate) layers: VarArray,
    pub(crate) graph: VarDictionary,
    pub(crate) environments: VarArray,
    pub(crate) render_settings: VarDictionary,
    pub(crate) camera_id: GString,
}
