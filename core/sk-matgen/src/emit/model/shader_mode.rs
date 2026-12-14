#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ShaderMode {
    Generated,
    Mesh,
    Instanced,
    Motion,
    MotionRandom,
}
