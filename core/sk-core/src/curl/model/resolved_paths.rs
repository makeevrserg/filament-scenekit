use crate::curl::model::CurlPaths;

pub(crate) struct ResolvedPaths<'a> {
    pub(crate) paths: &'a mut CurlPaths,
    pub(crate) is_rebuilt: bool,
}
