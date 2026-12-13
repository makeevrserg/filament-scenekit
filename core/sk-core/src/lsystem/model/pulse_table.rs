#[derive(Debug, Clone, PartialEq)]
pub struct PulseTable {
    pub rows: Vec<f32>,
    pub count: u32,
    pub capacity: u32,
    pub length: f32,
    pub tail: f32,
    pub spread: f32,
}
