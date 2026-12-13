use crate::manifest::model::Action;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct State {
    pub id: String,
    pub clip_ref: Option<String>,
    pub speed: f32,
    pub loop_mode: String,
    pub time_source: Option<TimeSource>,
    pub on_enter: Vec<Action>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            id: String::new(),
            clip_ref: None,
            speed: 1.0,
            loop_mode: "loop".into(),
            time_source: None,
            on_enter: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TimeSource {
    pub kind: String,
    pub ast: String,
}
