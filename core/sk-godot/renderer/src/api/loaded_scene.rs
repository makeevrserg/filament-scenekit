use crate::model::{BindingValue, Frame, FrameSize, RendererError, ViewCamera};
use std::time::Duration;

pub trait LoadedScene: Send + Sync {
    fn set_binding(&self, id: &str, value: &BindingValue) -> Result<(), RendererError>;

    fn fire_trigger(&self, id: &str) -> Result<(), RendererError>;

    fn set_camera(&self, camera: &ViewCamera) -> Result<(), RendererError>;

    fn advance(&self, elapsed: Duration) -> Result<(), RendererError>;

    fn render_frame(&self, size: FrameSize) -> Result<Frame, RendererError>;
}
