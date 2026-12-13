use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StepProgress {
    pub(crate) local: Duration,
    pub(crate) previous_local: Duration,
    pub(crate) duration: Duration,
    pub(crate) wrapped: bool,
    pub(crate) ended: bool,
}
