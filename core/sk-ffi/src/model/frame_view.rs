#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Record)]
pub struct FrameView {
    pub message_address: u64,
    pub message_length: u32,
    pub data_address: u64,
    pub data_length: u32,
    pub revision: u64,
    pub changed: bool,
}
