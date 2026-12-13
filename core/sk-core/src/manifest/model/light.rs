use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Light {
    pub id: String,
    pub light_type: Option<String>,
    pub color: Vec<f32>,
    pub intensity: f32,
    pub range: f32,
    pub inner_cone_angle: f32,
    pub outer_cone_angle: Option<f32>,
    pub cast_shadows: Option<bool>,
}
