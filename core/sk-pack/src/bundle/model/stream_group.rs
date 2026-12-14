use crate::bundle::model::StagedFile;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct StreamGroup {
    pub(crate) files: Vec<StagedFile>,
}
