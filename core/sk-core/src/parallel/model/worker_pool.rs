use rayon::ThreadPool;

pub(crate) struct WorkerPool {
    pub(crate) workers: usize,
    pub(crate) pool: Option<ThreadPool>,
}
