use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Curve {
    pub points: Vec<CurvePoint>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CurvePoint {
    pub x: f32,
    pub y: f32,
    pub interpolation: String,
    pub tangent_in: Option<[f32; 2]>,
    pub tangent_out: Option<[f32; 2]>,
}
