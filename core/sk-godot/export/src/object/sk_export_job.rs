#![expect(
    clippy::disallowed_types,
    reason = "godot_api macro expansion emits sibling items referencing std::sync::Mutex"
)]

use crate::model::{ExportProgress, ExportStepResult};

use crate::scope::TaskScope;

use crate::usecase::{
    BuildExportJobRequestUseCase, ResolveExportToolUseCase, RunExportStepsUseCase,
};
use godot::builtin::{GString, VarDictionary, vdict};
use godot::global::godot_error;
use godot::obj::Gd;
use godot::register::{GodotClass, godot_api};
use parking_lot::Mutex;
use sk_core::process::system::SystemToolRunner;
use std::iter;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

static EXPORT_JOBS: TaskScope = TaskScope::new();

#[derive(GodotClass)]
#[class(tool, no_init, base = RefCounted, rename = SKExportJob)]
pub struct SkExportJob {
    id: Option<u64>,
    cancel_flag: Arc<AtomicBool>,
    progress: Arc<Mutex<ExportProgress>>,
}

impl SkExportJob {
    fn fail_progress(progress: &Mutex<ExportProgress>, output: String) {
        let result = ExportStepResult {
            key: RunExportStepsUseCase::EXPORT_STEPS[0].key,
            code: -1,
            output,
        };
        let mut failed = progress.lock();
        let next = ExportProgress {
            step_index: failed.step_index,
            results: failed.results.iter().cloned().chain(iter::once(result)).collect(),
            is_done: true,
            is_ok: failed.is_ok,
            is_cancelled: failed.is_cancelled,
        };
        *failed = next;
    }

    pub fn abort_all() {
        EXPORT_JOBS.abort();
    }
}

#[godot_api]
impl SkExportJob {
    #[func]
    pub fn start(dir: GString, #[opt(default = "")] bundle_path: GString) -> Gd<SkExportJob> {
        let resolve_tool = ResolveExportToolUseCase::new();
        let request = BuildExportJobRequestUseCase::new().invoke(
            &dir,
            &bundle_path,
            resolve_tool.invoke("matc"),
            resolve_tool.invoke("basisu"),
        );
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(Mutex::new(ExportProgress::new()));
        let worker_cancel = Arc::clone(&cancel_flag);
        let worker_progress = Arc::clone(&progress);
        let work = move || {
            let runner = SystemToolRunner;
            RunExportStepsUseCase::new(&runner).invoke(&request, &worker_cancel, &worker_progress);
        };
        let spawned = EXPORT_JOBS.spawn(Arc::clone(&cancel_flag), work);
        let id = match spawned {
            Ok(id) => Some(id),
            Err(error) => {
                let output = format!("cannot start the export thread: {error}");
                godot_error!("SKExportJob.start: {output}");
                Self::fail_progress(&progress, output);
                None
            }
        };
        Gd::from_object(Self {
            id,
            cancel_flag,
            progress,
        })
    }

    #[func]
    pub fn poll(&self) -> VarDictionary {
        let progress = self.progress.lock().clone();
        let steps = RunExportStepsUseCase::EXPORT_STEPS;
        let step = steps.get(progress.step_index);
        let key = step.map(|step| step.key).unwrap_or_default();
        let label = step.map(|step| step.label).unwrap_or_default();
        vdict! {
            "done" => progress.is_done,
            "ok" => progress.is_ok,
            "cancelled" => progress.is_cancelled,
            "step_index" => progress.step_index as i64,
            "step_count" => steps.len() as i64,
            "key" => key,
            "label" => label,
            "results" => &progress.to_step_reports(),
        }
    }

    #[func]
    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }
}

impl Drop for SkExportJob {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            EXPORT_JOBS.stop(id);
        }
    }
}
