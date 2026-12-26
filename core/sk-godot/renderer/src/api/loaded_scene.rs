use crate::model::{BindingValue, Frame, FrameSize, RendererError};
use std::time::Duration;

pub trait LoadedScene: Send + Sync {
    fn set_binding(&self, id: &str, value: &BindingValue) -> Result<(), RendererError>;

    fn advance(&self, elapsed: Duration) -> Result<(), RendererError>;

    fn render_frame(&self, size: FrameSize) -> Result<Frame, RendererError>;
}
