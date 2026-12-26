use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ModuleTrack {
    pub(crate) transforms: Range<usize>,
    pub(crate) colors: Range<usize>,
    pub(crate) datablock: Option<u32>,
    pub(crate) generator_revision: u64,
    pub(crate) scale: Option<[f32; 3]>,
    pub(crate) revision: u64,
    pub(crate) table: Range<usize>,
    pub(crate) uniforms: Range<usize>,
    pub(crate) table_revision: u64,
    pub(crate) published_table_revision: u64,
    pub(crate) basis: Vec<u32>,
    pub(crate) positions_only: bool,
}
