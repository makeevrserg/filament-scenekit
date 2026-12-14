use crate::motion::model::MotionProgram;

pub(crate) struct GeneratorPlan {
    pub(crate) kind: GeneratorKind,
    pub(crate) generator: usize,
    pub(crate) node: usize,
    pub(crate) always: bool,
    pub(crate) uses_lsystem: bool,
    pub(crate) effectors: Vec<usize>,
    pub(crate) fields: Vec<usize>,
    pub(crate) nodes: Vec<usize>,
    pub(crate) motion: Option<MotionProgram>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum GeneratorKind {
    Lsystem,
    Cloner,
}
