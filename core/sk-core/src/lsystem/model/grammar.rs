use crate::lsystem::model::{Module, Rule, Uses};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Grammar {
    pub(crate) premise: Vec<Module>,
    pub(crate) rules: Vec<Rule>,
    pub(crate) by_symbol: Vec<SymbolRuleGroup>,
    pub(crate) derive_uses: Uses,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SymbolRuleGroup {
    pub(crate) symbol: char,
    pub(crate) rule_indices: Vec<usize>,
}
