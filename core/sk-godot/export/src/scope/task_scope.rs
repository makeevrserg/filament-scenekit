use godot::global::godot_error;
use parking_lot::Mutex;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;

pub struct TaskScope {
    running: Mutex<Vec<RunningJob>>,
    next_id: AtomicU64,
}

impl TaskScope {
    pub(crate) const fn new() -> Self {
        Self {
            running: Mutex::new(Vec::new()),
            next_id: AtomicU64::new(0),
        }
    }

    fn join_job(job: RunningJob) {
        job.cancel.store(true, Ordering::Relaxed);
        if job.handle.join().is_err() {
            godot_error!("SceneKit job {} panicked", job.id);
        }
    }

    fn join_finished_jobs(&self) {
        let finished: Vec<RunningJob> = self
            .running
            .lock()
            .extract_if(.., |job| job.handle.is_finished())
            .collect();
        for job in finished {
            Self::join_job(job);
        }
    }

    pub fn spawn(
        &self,
        cancel: Arc<AtomicBool>,
        work: impl FnOnce() + Send + 'static,
    ) -> std::io::Result<u64> {
        self.join_finished_jobs();
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let builder = std::thread::Builder::new().name(format!("sk-job-{id}"));
        #[expect(
            clippy::disallowed_methods,
            reason = "owner-approved exception: this TaskScope owns the JoinHandle and joins the thread on stop, on drop of its SKExportJob and on extension deinit"
        )]
        let handle = builder.spawn(work)?;
        self.running.lock().push(RunningJob { id, cancel, handle });
        Ok(id)
    }

    pub(crate) fn stop(&self, id: u64) {
        let mut running = self.running.lock();
        let position = running.iter().position(|job| job.id == id);
        let job = position.map(|index| running.swap_remove(index));
        drop(running);
        if let Some(job) = job {
            Self::join_job(job);
        }
    }

    pub(crate) fn abort(&self) {
        let running = std::mem::take(&mut *self.running.lock());
        for job in running {
            Self::join_job(job);
        }
    }
}

struct RunningJob {
    id: u64,
    cancel: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}
