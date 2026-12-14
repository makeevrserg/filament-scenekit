use crate::parallel::model::WorkerPool;
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::num::NonZero;
use std::sync::OnceLock;

#[cfg(any(target_os = "android", target_os = "ios"))]
const MIN_MOBILE_WORKERS: usize = 2;
const MAX_WORKERS: usize = 4;

static WORKER_COUNT: OnceLock<usize> = OnceLock::new();
static SHARED_POOL: OnceLock<Option<ThreadPool>> = OnceLock::new();

fn resolve_worker_count() -> usize {
    *WORKER_COUNT.get_or_init(|| {
        let cpus = std::thread::available_parallelism().map_or(1, NonZero::get);
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            (cpus / 2).clamp(MIN_MOBILE_WORKERS, MAX_WORKERS).min(cpus)
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            cpus.min(MAX_WORKERS)
        }
    })
}

fn resolve_shared_pool(workers: usize) -> Option<&'static ThreadPool> {
    if workers < 2 {
        return None;
    }
    SHARED_POOL
        .get_or_init(|| {
            ThreadPoolBuilder::new()
                .num_threads(workers)
                .thread_name(|index| format!("sk-worker-{index}"))
                .build()
                .ok()
        })
        .as_ref()
}

pub(crate) fn build_worker_pool() -> WorkerPool {
    let workers = resolve_worker_count();
    let _ = resolve_shared_pool(workers);
    WorkerPool { workers }
}

pub(crate) fn build_serial_worker_pool() -> WorkerPool {
    WorkerPool { workers: 1 }
}

impl WorkerPool {
    pub(crate) fn count(&self) -> usize {
        self.workers
    }

    pub(crate) fn run<R: Send>(&self, work: impl FnOnce() -> R + Send) -> R {
        match resolve_shared_pool(self.workers) {
            Some(pool) => pool.install(work),
            None => work(),
        }
    }

    pub(crate) fn drain_vec<T: Send>(&self, items: Vec<T>, work: impl Fn(T) + Sync + Send) {
        match resolve_shared_pool(self.workers) {
            Some(pool) => pool.install(|| items.into_par_iter().for_each(work)),
            None => items.into_iter().for_each(work),
        }
    }
}
