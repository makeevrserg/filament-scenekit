#[derive(Debug, Clone, PartialEq)]
pub enum BindingValue {
    Bool(bool),
    Number(f64),
    Text(String),
}
