use crate::lsystem::model::Arg;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Module {
    pub(crate) symbol: char,
    pub(crate) args: Vec<Arg>,
    pub(crate) lazy: bool,
}
