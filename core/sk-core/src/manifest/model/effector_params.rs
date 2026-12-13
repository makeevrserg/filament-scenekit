use crate::manifest::model::{Attract, Curl, Plain, PushApart, Random};
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EffectorParams {
    Plain(Plain),
    Random(Random),
    Attract(Attract),
    PushApart(PushApart),
    Curl(Curl),
    #[default]
    #[serde(other)]
    Unsupported,
}
