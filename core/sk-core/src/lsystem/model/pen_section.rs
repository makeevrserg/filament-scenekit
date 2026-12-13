use crate::lsystem::model::{Ruffle, WholeU32};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "PenSectionRaw")]
pub struct PenSection {
    pub kind: String,
    pub fold: f64,
    pub columns: u32,
    pub ruffle: Ruffle,
}

impl Default for PenSection {
    fn default() -> Self {
        Self {
            kind: "ribbon".into(),
            fold: 0.0,
            columns: 3,
            ruffle: Ruffle::default(),
        }
    }
}

impl From<PenSectionRaw> for PenSection {
    fn from(raw: PenSectionRaw) -> Self {
        let defaults = Self::default();
        Self {
            kind: raw.kind.unwrap_or(defaults.kind),
            fold: raw.fold.unwrap_or(defaults.fold),
            columns: raw.columns.map_or(defaults.columns, |whole| whole.0),
            ruffle: raw.ruffle.unwrap_or(defaults.ruffle),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct PenSectionRaw {
    kind: Option<String>,
    fold: Option<f64>,
    columns: Option<WholeU32>,
    ruffle: Option<Ruffle>,
}
