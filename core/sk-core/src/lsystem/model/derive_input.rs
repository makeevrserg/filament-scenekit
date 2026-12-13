use crate::lsystem::model::Grammar;

pub(crate) struct DeriveInput<'a> {
    pub(crate) grammar: &'a Grammar,
    pub(crate) generations: u32,
    pub(crate) growth: f64,
    pub(crate) seed: u64,
    pub(crate) params: &'a [f64],
    pub(crate) values: [f64; 3],
}
