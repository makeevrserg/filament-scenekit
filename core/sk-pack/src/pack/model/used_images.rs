use crate::pack::model::ColorSpace;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UsedImages {
    pub(crate) color_spaces: BTreeMap<usize, ColorSpace>,
    pub(crate) groups: Vec<Vec<usize>>,
}
