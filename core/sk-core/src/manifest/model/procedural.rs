use crate::manifest::model::{ProceduralPlane, ProceduralSphere};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Procedural {
    Sphere(ProceduralSphere),
    Plane(ProceduralPlane),
    #[serde(other)]
    Unsupported,
}
