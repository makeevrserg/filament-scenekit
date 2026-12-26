use crate::curl::model::CurlPaths;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DecodedCurlPaths {
    pub(crate) node: String,
    pub(crate) slot: Option<usize>,
    pub(crate) paths: CurlPaths,
}
