use crate::manifest::model::TypedValue;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Action {
    pub kind: String,
    pub binding_id: String,
    pub event_id: String,
    pub value: TypedValue,
}
