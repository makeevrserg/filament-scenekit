#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DeformerTrack {
    pub(crate) signature: Vec<f32>,
    pub(crate) scratch: Vec<f32>,
    pub(crate) revision: u64,
}
