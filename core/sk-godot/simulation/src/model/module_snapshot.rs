use sk_api::v1::ModuleFrame;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ModuleSnapshot<'a> {
    pub(crate) module: &'a ModuleFrame,
    pub(crate) data: &'a [u8],
}
