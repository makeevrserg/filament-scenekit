use crate::lsystem::model::{Num, Uses};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CompiledNum {
    pub(crate) num: Num,
    pub(crate) uses: Uses,
}
