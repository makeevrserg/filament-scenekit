use crate::manifest::model::{State, Transition};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Layer {
    pub id: String,
    pub states: Vec<State>,
    pub transitions: Vec<Transition>,
    pub initial_state_id: String,
    pub weight: f32,
    pub blend_mode: String,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            id: String::new(),
            states: Vec::new(),
            transitions: Vec::new(),
            initial_state_id: String::new(),
            weight: 1.0,
            blend_mode: "override".into(),
        }
    }
}
