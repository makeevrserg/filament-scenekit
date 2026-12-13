use crate::manifest::model::{Drive, FieldNoise};
use crate::math::model::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RandomShape {
    pub random_mode: RandomMode,
    pub seed: u64,
    pub scale: f32,
    pub relative_scale: Vec3,
    pub animation_speed: f32,
    pub loop_period: f32,
    pub drive: Drive,
    pub phase: f32,
    pub time_scale: f32,
    pub noise: FieldNoise,
}

impl Default for RandomShape {
    fn default() -> Self {
        Self {
            random_mode: RandomMode::Random,
            seed: 0,
            scale: 1.0,
            relative_scale: [100.0; 3],
            animation_speed: 0.0,
            loop_period: 0.0,
            drive: Drive::Auto,
            phase: 0.0,
            time_scale: 0.01,
            noise: FieldNoise::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RandomMode {
    #[default]
    Random,
    Noise,
    #[serde(other)]
    Unsupported,
}
