use std::num::NonZero;
use std::sync::{Mutex, OnceLock, PoisonError};

const MAX_WORKERS: usize = 4;

pub(crate) fn count_workers() -> usize {
    static WORKERS: OnceLock<usize> = OnceLock::new();
    *WORKERS.get_or_init(|| std::thread::available_parallelism().map_or(1, NonZero::get).min(MAX_WORKERS))
}

pub(crate) fn drain<I>(workers: usize, items: I, work: impl Fn(I::Item) + Sync)
where
    I: Iterator + Send,
    I::Item: Send,
{
    let queue = Mutex::new(items);
    std::thread::scope(|scope| {
        for _ in 1..workers {
            if std::thread::Builder::new().spawn_scoped(scope, || drain_queue(&queue, &work)).is_err() {
                break;
            }
        }
        drain_queue(&queue, &work);
    });
}

fn drain_queue<I: Iterator>(queue: &Mutex<I>, work: &impl Fn(I::Item)) {
    loop {
        let next = queue.lock().unwrap_or_else(PoisonError::into_inner).next();
        let Some(item) = next else { return };
        work(item);
    }
}
