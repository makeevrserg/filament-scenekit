use crate::model::Exchange;
use parking_lot::Mutex;

#[derive(uniffi::Object)]
pub struct SkCore {
    pub(crate) exchange: Mutex<Exchange>,
    pub(crate) module_colors: bool,
}
