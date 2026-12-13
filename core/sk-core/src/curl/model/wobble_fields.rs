use crate::math::model::Vec3;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct WobbleFields {
    pub(crate) key: WobbleKey,
    pub(crate) rest: Vec<Option<Vec3>>,
    pub(crate) stations: Vec<WobbleStation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct WobbleKey {
    pub(crate) seed: u64,
    pub(crate) roughness_bits: u32,
    pub(crate) scale_bits: u32,
    pub(crate) count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WobbleStation {
    pub(crate) first: Vec3,
    pub(crate) second: Vec3,
}
