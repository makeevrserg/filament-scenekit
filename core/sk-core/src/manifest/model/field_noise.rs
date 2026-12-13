use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FieldNoise {
    pub octaves: u32,
    pub omega: f32,
    pub lacunarity: f32,
    pub frequency: f32,
}

impl Default for FieldNoise {
    fn default() -> Self {
        Self {
            octaves: 1,
            omega: 1.0,
            lacunarity: 2.0,
            frequency: 1.0,
        }
    }
}
