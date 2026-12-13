#[derive(Debug, Clone, PartialEq)]
pub(crate) enum NodeState {
    Empty,
    Smooth {
        x: f64,
        v: f64,
        from: f64,
        to: f64,
        t: f64,
    },
    Count(f64),
    Toggle(bool),
}
