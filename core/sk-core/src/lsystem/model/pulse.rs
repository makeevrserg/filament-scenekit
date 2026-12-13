use crate::lsystem::model::{WholeU32, WholeU64};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "PulseRaw")]
pub struct Pulse {
    pub enabled: bool,
    pub emit: bool,
    pub capacity: u32,
    pub rate: f64,
    pub rate_jitter: f64,
    pub speed: f64,
    pub speed_jitter: f64,
    pub length: f64,
    pub tail: f64,
    pub spread: f64,
    pub color: [f64; 3],
    pub intensity: f64,
    pub seed: u64,
}

impl Default for Pulse {
    fn default() -> Self {
        Self {
            enabled: false,
            emit: false,
            capacity: 128,
            rate: 1.0,
            rate_jitter: 0.0,
            speed: 1.0,
            speed_jitter: 0.0,
            length: 0.01,
            tail: 0.1,
            spread: 0.0,
            color: [1.0; 3],
            intensity: 1.0,
            seed: 0,
        }
    }
}

impl From<PulseRaw> for Pulse {
    fn from(raw: PulseRaw) -> Self {
        let defaults = Self::default();
        Self {
            enabled: raw.enabled.unwrap_or(defaults.enabled),
            emit: raw.emit.unwrap_or(defaults.emit),
            capacity: raw.capacity.map_or(defaults.capacity, |whole| whole.0),
            rate: raw.rate.unwrap_or(defaults.rate),
            rate_jitter: raw.rate_jitter.unwrap_or(defaults.rate_jitter),
            speed: raw.speed.unwrap_or(defaults.speed),
            speed_jitter: raw.speed_jitter.unwrap_or(defaults.speed_jitter),
            length: raw.length.unwrap_or(defaults.length),
            tail: raw.tail.unwrap_or(defaults.tail),
            spread: raw.spread.unwrap_or(defaults.spread),
            color: raw.color.unwrap_or(defaults.color),
            intensity: raw.intensity.unwrap_or(defaults.intensity),
            seed: raw.seed.map_or(defaults.seed, |whole| whole.0),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct PulseRaw {
    enabled: Option<bool>,
    emit: Option<bool>,
    capacity: Option<WholeU32>,
    rate: Option<f64>,
    rate_jitter: Option<f64>,
    speed: Option<f64>,
    speed_jitter: Option<f64>,
    length: Option<f64>,
    tail: Option<f64>,
    spread: Option<f64>,
    color: Option<[f64; 3]>,
    intensity: Option<f64>,
    seed: Option<WholeU64>,
}
