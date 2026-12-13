use crate::lsystem::model::WholeU32;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "CurveSettingsRaw")]
pub struct CurveSettings {
    pub kind: String,
    pub subdivisions: u32,
    pub tension: f64,
}

impl Default for CurveSettings {
    fn default() -> Self {
        Self {
            kind: "catmull_rom".into(),
            subdivisions: 4,
            tension: 0.5,
        }
    }
}

impl From<CurveSettingsRaw> for CurveSettings {
    fn from(raw: CurveSettingsRaw) -> Self {
        let defaults = Self::default();
        Self {
            kind: raw.kind.unwrap_or(defaults.kind),
            subdivisions: raw
                .subdivisions
                .map_or(defaults.subdivisions, |whole| whole.0),
            tension: raw.tension.unwrap_or(defaults.tension),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CurveSettingsRaw {
    #[serde(rename = "type")]
    kind: Option<String>,
    subdivisions: Option<WholeU32>,
    tension: Option<f64>,
}
