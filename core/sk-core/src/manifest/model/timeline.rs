use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Timeline {
    pub id: String,
    pub duration: f32,
    pub loop_mode: String,
    pub keyed_objects: Vec<KeyedObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct KeyedObject {
    pub target: String,
    pub channels: Vec<Channel>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Channel {
    pub property: String,
    pub value_kind: String,
    pub keyframes: Vec<Keyframe>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Keyframe {
    pub time: f32,
    pub value: serde_json::Value,
    pub interpolation: Option<String>,
    pub tangent_mode: Option<String>,
    pub tangent_in: Option<Tangent>,
    pub tangent_out: Option<Tangent>,
    pub broken: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Tangent {
    pub dt: f32,
    pub dv: serde_json::Value,
}
