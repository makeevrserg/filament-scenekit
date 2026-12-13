use crate::scene::model::{AnimatedObject, GeneratorPlan};

pub(crate) struct Plan {
    pub(crate) objects: Vec<AnimatedObject>,
    pub(crate) channel_objects: Vec<Option<usize>>,
    pub(crate) properties: Vec<PropertyChannel>,
    pub(crate) generators: Vec<GeneratorPlan>,
    pub(crate) lsystem_count: usize,
    pub(crate) deformers: Vec<DeformerLink>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PropertyChannel {
    pub(crate) channel: usize,
    pub(crate) pointer: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DeformerLink {
    pub(crate) mesh: usize,
    pub(crate) node: usize,
}
