use crate::lsystem::model::{Num, Uses};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Arg {
    pub(crate) num: Num,
    pub(crate) uses: Uses,
}
