use crate::lsystem::model::{Derived, Drawing, Emitter, Geometry, Grammar, LSystemError, Scratch};

#[derive(Debug, Clone)]
pub struct LSystem {
    pub(crate) source: GrammarSource,
    pub(crate) grammar: Option<Result<Grammar, LSystemError>>,
    pub(crate) derived: Option<CachedDerived>,
    pub(crate) key: Vec<u64>,
    pub(crate) epoch: u64,
    pub(crate) drawing: Drawing,
    pub(crate) scratch: Scratch,
    pub(crate) geometry: Geometry,
    pub(crate) emitter: Emitter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GrammarSource {
    pub(crate) premise: String,
    pub(crate) rules: String,
    pub(crate) param_names: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct CachedDerived {
    pub(crate) key: Vec<u64>,
    pub(crate) derived: Derived,
}
