use crate::model::{PrepareError, PreparedScene};

pub(crate) struct PrepareResult {
    pub(crate) generation: u64,
    pub(crate) outcome: Result<PreparedScene, PrepareError>,
}
