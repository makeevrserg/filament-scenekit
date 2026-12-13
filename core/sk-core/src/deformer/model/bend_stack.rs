use crate::deformer::model::BendStep;

#[derive(Debug, Clone, PartialEq)]
pub struct BendStack {
    pub(crate) steps: Vec<BendStep>,
}
