use crate::manifest::model::{LinearShape, RandomShape, SphereShape};
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Shape {
    Sphere(SphereShape),
    Linear(LinearShape),
    Random(RandomShape),
    #[default]
    #[serde(other)]
    Unsupported,
}
