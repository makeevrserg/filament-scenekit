#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Builtin {
    Age,
    Born,
    Growth,
    Level,
    Index,
    Total,
    Length,
    Move,
    Scale,
    Rotate,
    X,
    Y,
    Z,
    Rnd,
}

impl Builtin {
    pub(crate) const COUNT: usize = 14;
}
