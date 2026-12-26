use std::io;

#[derive(Debug, thiserror::Error)]
pub enum FilamentStartError {
    #[error("there is no 3D viewport to draw in")]
    Viewport,
    #[error("{owner} already uses this viewport for Filament; switch it to Godot first")]
    ViewportTaken { owner: String },
    #[error("cannot start the renderer thread: {0}")]
    Thread(#[from] io::Error),
}
