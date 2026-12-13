#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum FadeCurve {
    Linear,
    Cubic,
    Hold,
}
