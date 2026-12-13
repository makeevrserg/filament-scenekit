#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct EffectorSlot {
    pub(crate) slot: usize,
    pub(crate) effector: usize,
}
