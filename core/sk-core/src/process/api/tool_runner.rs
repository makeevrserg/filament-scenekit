use crate::process::model::{ToolOutput, ToolRunError};
use std::process::Command;
use std::sync::atomic::AtomicBool;

pub trait ToolRunner: Send + Sync {
    fn run_tool(
        &self,
        command: &mut Command,
        cancel: &AtomicBool,
    ) -> Result<ToolOutput, ToolRunError>;
}
