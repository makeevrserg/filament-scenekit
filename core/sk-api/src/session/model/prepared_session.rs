use sk_core::scene::model::Prepared;
use std::sync::Arc;

pub struct PreparedSession {
    pub(crate) prepared: Arc<Prepared>,
}
