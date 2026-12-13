use crate::lsystem::model::Builtin;

pub(crate) struct EvalEnv<'a> {
    pub(crate) builtins: &'a [f64; Builtin::COUNT],
    pub(crate) params: &'a [f64],
    pub(crate) args: &'a [f64],
}
