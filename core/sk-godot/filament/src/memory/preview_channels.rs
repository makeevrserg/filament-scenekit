use crate::memory::Mailbox;
use crate::model::{PrepareRequest, PrepareResult, RenderOutput, RenderRequest};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[derive(Clone)]
pub(crate) struct PreviewChannels {
    pub(crate) prepare_requests: Arc<Mailbox<PrepareRequest>>,
    pub(crate) prepare_results: Arc<Mailbox<PrepareResult>>,
    pub(crate) render_requests: Arc<Mailbox<RenderRequest>>,
    pub(crate) render_outputs: Arc<Mailbox<RenderOutput>>,
    pub(crate) cancel: Arc<AtomicBool>,
}

impl PreviewChannels {
    pub(crate) fn new() -> Self {
        Self {
            prepare_requests: Arc::new(Mailbox::new()),
            prepare_results: Arc::new(Mailbox::new()),
            render_requests: Arc::new(Mailbox::new()),
            render_outputs: Arc::new(Mailbox::new()),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}
