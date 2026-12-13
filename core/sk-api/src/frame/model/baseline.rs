#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Baseline<'a> {
    InPlace,
    Previous(&'a [u8]),
    Nothing,
}
