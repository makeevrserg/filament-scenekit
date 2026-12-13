use crate::curl::model::{CurlPaths, WobbleFields};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CurlCache {
    pub(crate) paths: Option<CurlPaths>,
    pub(crate) wobble: Option<WobbleFields>,
}
