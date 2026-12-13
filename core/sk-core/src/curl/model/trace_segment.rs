use crate::curl::model::CurlMotion;
use crate::math::model::Vec3;

pub(crate) struct TraceSegment<'a> {
    pub(crate) scales: &'a [f32],
    pub(crate) paths: &'a mut [Vec<Vec3>],
    pub(crate) ended: &'a mut [bool],
    pub(crate) motions: &'a [Option<CurlMotion>],
}
