use crate::manifest::model::Curve;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Remap {
    pub enabled: bool,
    pub strength: f32,
    pub invert: bool,
    pub inner_offset: f32,
    pub min: f32,
    pub max: f32,
    pub clamp_min: bool,
    pub clamp_max: bool,
    pub multiplier: f32,
    pub contour: Contour,
}

impl Default for Remap {
    fn default() -> Self {
        Self {
            enabled: true,
            strength: 1.0,
            invert: false,
            inner_offset: 0.0,
            min: 0.0,
            max: 1.0,
            clamp_min: false,
            clamp_max: false,
            multiplier: 1.0,
            contour: Contour::default(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Contour {
    pub mode: String,
    pub curve: Curve,
}
