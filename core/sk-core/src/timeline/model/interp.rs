#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Interp {
    Spline,
    Linear,
    Step,
}
