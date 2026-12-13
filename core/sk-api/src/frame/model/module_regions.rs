use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModuleRegions {
    pub(crate) transforms: Range<usize>,
    pub(crate) colors: Range<usize>,
    pub(crate) table: Range<usize>,
    pub(crate) uniforms: Range<usize>,
}
