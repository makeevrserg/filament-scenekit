use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Camera {
    pub id: String,
    pub yfov: Option<f32>,
    pub znear: Option<f32>,
    pub zfar: Option<f32>,
    pub aperture: Option<f32>,
}
