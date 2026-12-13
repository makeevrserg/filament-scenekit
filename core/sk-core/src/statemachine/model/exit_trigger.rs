use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ExitTrigger {
    At(Duration),
    Fraction(f64),
    End,
}
