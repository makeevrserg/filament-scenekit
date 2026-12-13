use rayon::iter::{ParallelBridge, ParallelIterator};
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::num::NonZero;
use std::sync::OnceLock;

const MAX_WORKERS: usize = 4;

pub(crate) fn count_workers() -> usize {
    static WORKERS: OnceLock<usize> = OnceLock::new();
    *WORKERS.get_or_init(|| std::thread::available_parallelism().map_or(1, NonZero::get).min(MAX_WORKERS))
}

fn pool() -> Option<&'static ThreadPool> {
    static POOL: OnceLock<Option<ThreadPool>> = OnceLock::new();
    POOL.get_or_init(|| ThreadPoolBuilder::new().num_threads(count_workers()).thread_name(|i| format!("sk-worker-{i}")).build().ok())
        .as_ref()
}

pub(crate) fn drain<I>(items: I, work: impl Fn(I::Item) + Sync + Send)
where
    I: Iterator + Send,
    I::Item: Send,
{
    match pool() {
        Some(pool) => pool.install(|| items.par_bridge().for_each(work)),
        None => items.for_each(work),
    }
}
