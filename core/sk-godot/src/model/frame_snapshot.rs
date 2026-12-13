use sk_api::v1::Frame;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FrameSnapshot<'a> {
    pub(crate) frame: &'a Frame,
    pub(crate) data: &'a [u8],
}
