use sk_godot_renderer::model::Frame;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RenderOutput {
    pub(crate) frame: Option<RenderedFrame>,
    pub(crate) failure: Option<RenderFailure>,
    pub(crate) warnings: Vec<RenderWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RenderedFrame {
    pub(crate) generation: u64,
    pub(crate) frame: Frame,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RenderFailure {
    pub(crate) generation: u64,
    pub(crate) message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RenderWarning {
    pub(crate) generation: u64,
    pub(crate) message: String,
}
