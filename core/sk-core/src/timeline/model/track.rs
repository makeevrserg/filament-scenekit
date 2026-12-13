use crate::timeline::model::TimelineCurve;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Track {
    pub(crate) channel: usize,
    pub(crate) curve: TimelineCurve,
}
