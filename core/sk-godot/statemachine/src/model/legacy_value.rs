#[derive(Debug, Clone, PartialEq)]
pub(crate) enum LegacyValue {
    Flag(bool),
    Number(f64),
    Text(String),
}
