use crate::lsystem::model::PenSection;
use crate::manifest::model::Curve;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pen {
    pub section: PenSection,
    pub width: f64,
    pub taper: Option<Curve>,
    pub material: Option<String>,
}
