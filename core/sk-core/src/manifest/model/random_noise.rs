use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RandomNoise {
    pub scale: f32,
    pub evolution: f32,
    pub octaves: u32,
    pub loop_cells: u32,
}

impl Default for RandomNoise {
    fn default() -> Self {
        Self {
            scale: 1.0,
            evolution: 0.0,
            octaves: 1,
            loop_cells: 1,
        }
    }
}
