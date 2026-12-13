#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AnimatedObject {
    pub(crate) kind: ObjectKind,
    pub(crate) targets: Vec<usize>,
    pub(crate) channels: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ObjectKind {
    Node,
    Effector,
    Field,
    Generator,
}
