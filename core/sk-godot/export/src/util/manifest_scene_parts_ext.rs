use crate::model::ManifestSceneParts;
use godot::builtin::{VarArray, VarDictionary, varray, vdict};

impl ManifestSceneParts {
    pub(crate) fn build_scene_section(&self) -> VarDictionary {
        let state_machine = vdict! {
            "id" => "main",
            "name" => "Main",
            "states" => &VarArray::new(),
            "transitions" => &VarArray::new(),
            "initialStateId" => "entry",
            "layers" => &self.layers,
        };
        vdict! {
            "stateMachines" => &varray![&state_machine],
            "environments" => &self.environments,
        }
    }
}
