use crate::model::FrameSize;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Frame {
    pub size: FrameSize,
    pub rgba: Vec<u8>,
}
