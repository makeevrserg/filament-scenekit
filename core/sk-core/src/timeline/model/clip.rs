use crate::timeline::model::Track;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Clip {
    pub(crate) duration: Duration,
    pub(crate) tracks: Vec<Track>,
}
