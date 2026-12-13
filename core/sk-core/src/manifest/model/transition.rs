use crate::manifest::model::{Action, TypedValue};
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Transition {
    pub id: String,
    pub from: String,
    pub to: String,
    pub when: Vec<Condition>,
    pub exit_time: Option<ExitTime>,
    pub duration_ms: f32,
    pub pause_when_exiting: bool,
    pub interpolation: String,
    pub easing: serde_json::Value,
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExitTime {
    pub kind: String,
    pub value: f32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Condition {
    pub kind: String,
    pub binding_id: String,
    pub op: String,
    pub value: TypedValue,
    pub ast: String,
}
