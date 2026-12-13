use crate::manifest::model::Layer;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SceneDef {
    pub state_machines: Vec<StateMachine>,
    pub environments: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StateMachine {
    pub id: String,
    pub layers: Vec<Layer>,
}
