use crate::binding::model::BindingEntry;
use crate::value::model::Value;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub(crate) struct Bindings {
    pub(crate) order: Vec<String>,
    pub(crate) kinds: HashMap<String, String>,
    pub(crate) values: HashMap<String, Value>,
    pub(crate) defaults: HashMap<String, Value>,
    pub(crate) queued: Vec<BindingEntry>,
    pub(crate) pending: HashSet<String>,
    pub(crate) fired: HashSet<String>,
}
