use crate::lsystem::model::WholeU32;
use crate::manifest::model::Curve;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(from = "RenderRaw")]
pub struct Render {
    pub mode: String,
    pub radial: u32,
    pub cap_ends: bool,
    pub cap_style: String,
    pub material: Option<String>,
    pub start: f64,
    pub end: f64,
    pub offset: f64,
    pub taper: Option<Curve>,
}

impl Default for Render {
    fn default() -> Self {
        Self {
            mode: "sweep".into(),
            radial: 6,
            cap_ends: true,
            cap_style: "flat".into(),
            material: None,
            start: 0.0,
            end: 1.0,
            offset: 0.0,
            taper: None,
        }
    }
}

impl From<RenderRaw> for Render {
    fn from(raw: RenderRaw) -> Self {
        let defaults = Self::default();
        Self {
            mode: raw.mode.unwrap_or(defaults.mode),
            radial: raw.radial.map_or(defaults.radial, |whole| whole.0),
            cap_ends: raw.cap_ends.unwrap_or(defaults.cap_ends),
            cap_style: raw.cap_style.unwrap_or(defaults.cap_style),
            material: raw.material,
            start: raw.start.unwrap_or(defaults.start),
            end: raw.end.unwrap_or(defaults.end),
            offset: raw.offset.unwrap_or(defaults.offset),
            taper: raw.taper,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RenderRaw {
    mode: Option<String>,
    radial: Option<WholeU32>,
    cap_ends: Option<bool>,
    cap_style: Option<String>,
    material: Option<String>,
    start: Option<f64>,
    end: Option<f64>,
    offset: Option<f64>,
    taper: Option<Curve>,
}
