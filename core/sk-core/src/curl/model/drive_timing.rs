use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DriveTiming {
    pub(crate) drive_time: Duration,
    pub(crate) phase: f32,
    pub(crate) loop_period: f64,
}
