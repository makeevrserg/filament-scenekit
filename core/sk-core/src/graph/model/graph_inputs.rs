use crate::binding::model::Bindings;
use crate::value::model::Value;

pub(crate) struct GraphInputs<'a> {
    pub(crate) bindings: &'a mut Bindings,
    pub(crate) dt_ms: f64,
    pub(crate) values: &'a [Option<Value>],
    pub(crate) base: &'a [Option<Value>],
}
