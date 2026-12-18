use crate::astc::model::Basisu;
use sk_core::process::api::ToolRunner;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy)]
pub(crate) struct BakeTools<'a> {
    pub(crate) basisu: &'a Basisu,
    pub(crate) runner: &'a dyn ToolRunner,
    pub(crate) cancel: &'a AtomicBool,
}
