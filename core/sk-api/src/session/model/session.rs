use crate::frame::model::Publisher;
use sk_core::scene::model::{Prepared, Scene};
use std::collections::HashMap;
use std::sync::Arc;

pub struct Session {
    pub(crate) prepared: Arc<Prepared>,
    pub(crate) initial: Option<Scene>,
    pub(crate) scene: Scene,
    pub(crate) publisher: Publisher,
    pub(crate) is_pristine: bool,
    pub(crate) active_slot: String,
    pub(crate) slots: HashMap<String, Scene>,
}
