use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProceduralSphere {
    pub radius: f32,
    pub segments: u32,
    pub topology: String,
}

impl Default for ProceduralSphere {
    fn default() -> Self {
        Self {
            radius: 0.5,
            segments: 16,
            topology: "standard".into(),
        }
    }
}
