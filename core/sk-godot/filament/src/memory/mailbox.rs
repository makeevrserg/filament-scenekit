use parking_lot::{Condvar, Mutex};
use std::time::Duration;

pub(crate) struct Mailbox<T> {
    pending: Mutex<Option<T>>,
    arrived: Condvar,
}

impl<T> Mailbox<T> {
    pub(crate) fn new() -> Self {
        Self {
            pending: Mutex::new(None),
            arrived: Condvar::new(),
        }
    }

    pub(crate) fn post(&self, merge: impl FnOnce(Option<T>) -> T) {
        let mut pending = self.pending.lock();
        let next = merge(pending.take());
        *pending = Some(next);
        drop(pending);
        self.arrived.notify_one();
    }

    pub(crate) fn take(&self) -> Option<T> {
        self.pending.lock().take()
    }

    pub(crate) fn wait(&self, limit: Duration) -> Option<T> {
        let mut pending = self.pending.lock();
        if pending.is_none() {
            self.arrived.wait_for(&mut pending, limit);
        }
        pending.take()
    }
}
