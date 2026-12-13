use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Radial {
    pub count: u32,
    pub radius: f32,
    pub plane: Plane,
    pub start: f32,
    pub end: f32,
    pub align: bool,
}

impl Default for Radial {
    fn default() -> Self {
        Self {
            count: 1,
            radius: 1.0,
            plane: Plane::Xz,
            start: 0.0,
            end: 360.0,
            align: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Plane {
    Xy,
    #[default]
    Xz,
    Zy,
}
