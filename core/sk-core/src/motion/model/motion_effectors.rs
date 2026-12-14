use crate::motion::model::EffectorSlot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MotionEffectors {
    pub(crate) attract: Option<EffectorSlot>,
    pub(crate) curl: Option<EffectorSlot>,
    pub(crate) pre_random: Option<EffectorSlot>,
    pub(crate) random: Option<EffectorSlot>,
}
