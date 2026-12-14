#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Generated,
    Mesh,
    Instanced,
    Flow,
    Motion,
    MotionPass,
}
