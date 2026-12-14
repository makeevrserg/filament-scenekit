use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BakedCurlPaths {
    pub node: String,
    pub slot: Option<usize>,
    pub key: [u32; 4],
    pub scale_bits: u32,
    pub lengths: Vec<u32>,
    pub ended: Vec<u32>,
    pub points: String,
}
