use crate::lsystem::model::{CurveSettings, ModuleBinding, Pen, Pulse, Render, Values};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Recipe {
    pub premise: String,
    pub rules: String,
    pub context_ignore: String,
    pub growth: f64,
    pub values: Values,
    pub params: BTreeMap<String, f64>,
    pub curve: CurveSettings,
    pub render: Render,
    pub modules: BTreeMap<String, ModuleBinding>,
    pub pens: BTreeMap<String, Pen>,
    pub pulse: Option<Pulse>,
}
