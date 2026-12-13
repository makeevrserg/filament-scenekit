use crate::v1::Frame;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Published<'a> {
    pub frame: &'a Frame,
    pub data: &'a [u8],
    pub changed: bool,
}
