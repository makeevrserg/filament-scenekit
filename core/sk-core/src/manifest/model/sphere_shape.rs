use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SphereShape {
    pub radius: f32,
}

impl Default for SphereShape {
    fn default() -> Self {
        Self { radius: 1.0 }
    }
}
