use crate::memory::Mailbox;
use crate::model::{PrepareError, PrepareRequest, PrepareResult};
use crate::usecase::PrepareSceneUseCase;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub(crate) struct PrepareWorker {
    prepare_scene: PrepareSceneUseCase,
    requests: Arc<Mailbox<PrepareRequest>>,
    results: Arc<Mailbox<PrepareResult>>,
    cancel: Arc<AtomicBool>,
}

impl PrepareWorker {
    pub(crate) fn new(
        prepare_scene: PrepareSceneUseCase,
        requests: Arc<Mailbox<PrepareRequest>>,
        results: Arc<Mailbox<PrepareResult>>,
        cancel: Arc<AtomicBool>,
    ) -> Self {
        Self {
            prepare_scene,
            requests,
            results,
            cancel,
        }
    }

    pub(crate) fn run(&self) {
        while !self.cancel.load(Ordering::Relaxed) {
            let Some(request) = self.requests.wait(Self::WAIT_LIMIT) else {
                continue;
            };
            let outcome = self.prepare_scene.invoke(&request);
            if matches!(outcome, Err(PrepareError::Cancelled)) {
                continue;
            }
            let result = PrepareResult {
                generation: request.generation,
                outcome,
            };
            self.results.post(|_| result);
        }
    }

    const WAIT_LIMIT: Duration = Duration::from_millis(250);
}
