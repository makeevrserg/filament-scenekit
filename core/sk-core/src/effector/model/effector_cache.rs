use crate::curl::model::CurlCache;
use crate::effector::model::RandomSample;
use crate::math::model::Vec3;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct EffectorCache {
    pub(crate) curl: CurlCache,
    pub(crate) random_key: Option<[u32; 4]>,
    pub(crate) random: Vec<Option<CachedRandomSample>>,
    pub(crate) weights: Vec<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CachedRandomSample {
    pub(crate) position: Vec3,
    pub(crate) sample: RandomSample,
}
