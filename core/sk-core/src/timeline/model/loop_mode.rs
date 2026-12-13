#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum LoopMode {
    Loop,
    Once,
    PingPong,
}
