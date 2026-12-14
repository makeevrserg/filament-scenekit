use crate::motion::model::EffectorSlot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MotionProgram {
    pub(crate) attract: Option<usize>,
    pub(crate) curl: Option<EffectorSlot>,
    pub(crate) pre_random: Option<EffectorSlot>,
    pub(crate) random: Option<EffectorSlot>,
    pub(crate) path_points: usize,
    pub(crate) datablocks: Vec<String>,
}
