use crate::deformer::model::{Bend, DeformerFrame};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BendStep {
    pub(crate) frame: DeformerFrame,
    pub(crate) bend: Bend,
}
