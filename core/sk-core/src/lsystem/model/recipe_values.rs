use crate::lsystem::model::WholeU64;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "ValuesRaw")]
pub struct Values {
    pub angle: f64,
    pub step: f64,
    pub scale: f64,
    pub tropism: f64,
    pub randomness: f64,
    pub seed: u64,
    pub move_multiplier: f64,
    pub angle_multiplier: f64,
    pub scale_multiplier: f64,
    pub grow_angle: bool,
    pub grow_scale: bool,
    pub grow_move: bool,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            angle: 25.7,
            step: 0.12,
            scale: 0.02,
            tropism: 0.05,
            randomness: 0.0,
            seed: 1337,
            move_multiplier: 0.9,
            angle_multiplier: 1.0,
            scale_multiplier: 0.8,
            grow_angle: true,
            grow_scale: true,
            grow_move: true,
        }
    }
}

impl From<ValuesRaw> for Values {
    fn from(raw: ValuesRaw) -> Self {
        let defaults = Self::default();
        Self {
            angle: raw.angle.unwrap_or(defaults.angle),
            step: raw.step.unwrap_or(defaults.step),
            scale: raw.scale.unwrap_or(defaults.scale),
            tropism: raw.tropism.unwrap_or(defaults.tropism),
            randomness: raw.randomness.unwrap_or(defaults.randomness),
            seed: raw.seed.map_or(defaults.seed, |whole| whole.0),
            move_multiplier: raw.move_multiplier.unwrap_or(defaults.move_multiplier),
            angle_multiplier: raw.angle_multiplier.unwrap_or(defaults.angle_multiplier),
            scale_multiplier: raw.scale_multiplier.unwrap_or(defaults.scale_multiplier),
            grow_angle: raw.grow_angle.unwrap_or(defaults.grow_angle),
            grow_scale: raw.grow_scale.unwrap_or(defaults.grow_scale),
            grow_move: raw.grow_move.unwrap_or(defaults.grow_move),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ValuesRaw {
    angle: Option<f64>,
    #[serde(rename = "move")]
    step: Option<f64>,
    scale: Option<f64>,
    tropism: Option<f64>,
    randomness: Option<f64>,
    seed: Option<WholeU64>,
    move_multiplier: Option<f64>,
    angle_multiplier: Option<f64>,
    scale_multiplier: Option<f64>,
    grow_angle: Option<bool>,
    grow_scale: Option<bool>,
    grow_move: Option<bool>,
}
