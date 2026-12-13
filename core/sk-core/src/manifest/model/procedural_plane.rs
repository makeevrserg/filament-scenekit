use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProceduralPlane {
    pub size: [f32; 2],
    pub segments: [u32; 2],
    pub orientation: String,
}

impl Default for ProceduralPlane {
    fn default() -> Self {
        Self {
            size: [1.0, 1.0],
            segments: [1, 1],
            orientation: "posY".into(),
        }
    }
}
