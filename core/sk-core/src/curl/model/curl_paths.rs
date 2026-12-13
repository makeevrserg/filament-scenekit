use crate::curl::model::CurlMotion;
use crate::math::model::Vec3;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CurlPaths {
    pub(crate) key: [u32; 4],
    pub(crate) scales: Vec<f32>,
    pub(crate) paths: Vec<Vec<Vec3>>,
    pub(crate) ended: Vec<bool>,
    pub(crate) motions: Vec<Option<CurlMotion>>,
    pub(crate) cursor: usize,
}
