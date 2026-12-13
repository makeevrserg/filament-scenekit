use crate::timeline::model::LoopMode;
use std::time::Duration;

pub(crate) fn resolve_loop_mode(text: &str) -> LoopMode {
    match text {
        "oneShot" | "once" => LoopMode::Once,
        "pingPong" => LoopMode::PingPong,
        _ => LoopMode::Loop,
    }
}

impl LoopMode {
    pub(crate) fn compute_local_time(self, elapsed: Duration, duration: Duration) -> Duration {
        match self {
            LoopMode::PingPong if elapsed > duration => {
                duration.saturating_mul(2).saturating_sub(elapsed)
            }
            _ => elapsed,
        }
    }
}
