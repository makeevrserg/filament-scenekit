use crate::manifest::model::Drive;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Curl {
    pub mode: String,
    pub scale: f32,
    pub seed: u64,
    pub octaves: u32,
    pub roughness: f32,
    pub travel: f32,
    pub loop_period: f32,
    pub time_scale: f32,
    pub drive: Drive,
    pub phase: f32,
    pub laps_min: u32,
    pub laps_max: u32,
    pub follow: f32,
    pub align: f32,
    pub align_axis: String,
    pub life: f32,
    pub birth_spread: f32,
    pub fade_in: f32,
    pub fade_out: f32,
    pub phase_spread: f32,
}

impl Default for Curl {
    fn default() -> Self {
        Self {
            mode: "stream".into(),
            scale: 1.0,
            seed: 0,
            octaves: 1,
            roughness: 0.0,
            travel: 1.0,
            loop_period: 5.0,
            time_scale: 1.0,
            drive: Drive::Auto,
            phase: 0.0,
            laps_min: 1,
            laps_max: 1,
            follow: 1.0,
            align: 0.0,
            align_axis: "+y".into(),
            life: 1.0,
            birth_spread: 1.0,
            fade_in: 0.0,
            fade_out: 0.0,
            phase_spread: 1.0,
        }
    }
}
