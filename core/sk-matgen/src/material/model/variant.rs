use crate::material::model::Kind;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Variant {
    pub kind: Kind,
    pub shader: String,
    pub key: String,
}
