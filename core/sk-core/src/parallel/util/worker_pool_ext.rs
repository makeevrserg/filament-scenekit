use crate::parallel::model::WorkerPool;
use rayon::ThreadPoolBuilder;
use rayon::iter::{ParallelBridge as _, ParallelIterator as _};
use std::num::NonZero;

const MAX_WORKERS: usize = 4;

pub(crate) fn build_worker_pool() -> WorkerPool {
    let workers = std::thread::available_parallelism()
        .map_or(1, NonZero::get)
        .min(MAX_WORKERS);
    let pool = if workers >= 2 {
        ThreadPoolBuilder::new()
            .num_threads(workers)
            .thread_name(|index| format!("sk-worker-{index}"))
            .build()
            .ok()
    } else {
        None
    };
    WorkerPool { workers, pool }
}

impl WorkerPool {
    pub(crate) fn count(&self) -> usize {
        self.workers
    }

    pub(crate) fn drain<I>(&self, items: I, work: impl Fn(I::Item) + Sync + Send)
    where
        I: Iterator + Send,
        I::Item: Send,
    {
        match self.pool.as_ref() {
            Some(pool) => pool.install(|| items.par_bridge().for_each(work)),
            None => items.for_each(work),
        }
    }
}
