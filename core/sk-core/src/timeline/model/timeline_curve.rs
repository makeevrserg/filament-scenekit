use crate::timeline::model::Key;
use crate::value::model::Value;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TimelineCurve {
    pub(crate) keys: Vec<Key>,
    pub(crate) discrete: Option<Vec<Value>>,
}
