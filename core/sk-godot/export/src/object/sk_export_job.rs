#![expect(
    clippy::disallowed_types,
    reason = "godot_api macro expansion emits sibling items referencing std::sync::Mutex"
)]

use crate::model::{
    ExportJobRequest, ExportProgress, ExportStep, ExportStepKind, ExportStepOutcome, ToolStep,
};

use crate::scope::TaskScope;

use crate::usecase::{
    BuildExportJobRequestUseCase, RenderFirstFrameUseCase, ResolveExportToolUseCase,
    RunToolStepUseCase,
};
use godot::builtin::{GString, VarDictionary, vdict};
use godot::classes::{Os, ProjectSettings};
use godot::global::godot_error;
use godot::obj::{Gd, Singleton};
use godot::register::{GodotClass, godot_api};
use parking_lot::Mutex;
use sk_core::process::system::SystemToolRunner;
use sk_godot_renderer::system::{ProcessLocale, SystemRendererLoader};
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
        let outcome = ExportStepOutcome::Finished { code: -1, output };
        let mut current = progress.lock();
        let failed = current.add_outcome(Self::EXPORT_STEPS[0].key, outcome);
        *current = failed;
    }

    pub(crate) fn run_steps(
        request: &ExportJobRequest,
        cancel: &AtomicBool,
        progress: &Mutex<ExportProgress>,
    ) {
        let runner = SystemToolRunner;
        let loader = SystemRendererLoader::new(request.cache_root.clone());
        let run_tool_step = RunToolStepUseCase::new(&runner);
        let render_first_frame = RenderFirstFrameUseCase::new(&loader);
        for (index, step) in Self::EXPORT_STEPS.iter().enumerate() {
            let mut current = progress.lock();
            let entered = current.enter_step(index);
            *current = entered;
            drop(current);
            let outcome = match step.kind {
                ExportStepKind::Tool(tool_step) => run_tool_step.invoke(tool_step, request, cancel),
                ExportStepKind::FirstFrame => render_first_frame.invoke(request, cancel),
            };
            let mut current = progress.lock();
            let next = current.add_outcome(step.key, outcome);
            let is_done = next.is_done;
            *current = next;
            if is_done {
                return;
            }
        }
        let mut current = progress.lock();
        let completed = current.complete();
        *current = completed;
    }

    pub fn start_with_bindings(
        dir: &GString,
        bundle_path: &GString,
        binding_values: &VarDictionary,
    ) -> Gd<SkExportJob> {
        let resolve_tool =
            ResolveExportToolUseCase::new(ProjectSettings::singleton(), Os::singleton());
        let request = BuildExportJobRequestUseCase::new().invoke(
            dir,
            bundle_path,
            resolve_tool.invoke("matc"),
            resolve_tool.invoke("basisu"),
            binding_values,
        );
        ProcessLocale::keep_on_thread();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(Mutex::new(ExportProgress::new()));
        let worker_cancel = Arc::clone(&cancel_flag);
        let worker_progress = Arc::clone(&progress);
        let work = move || Self::run_steps(&request, &worker_cancel, &worker_progress);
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

    pub fn stop(&self) {
        if let Some(id) = self.id {
            EXPORT_JOBS.stop(id);
        }
    }

    pub fn abort_all() {
        EXPORT_JOBS.abort();
    }

    pub fn job_scope() -> &'static TaskScope {
        &EXPORT_JOBS
    }

    const EXPORT_STEPS: [ExportStep; 4] = [
        Self::MATGEN_STEP,
        Self::MATGEN_MOBILE_STEP,
        Self::PACK_STEP,
        Self::FIRST_FRAME_STEP,
    ];
    const MATGEN_STEP: ExportStep = ExportStep {
        key: "matgen",
        label: "Compiling desktop shaders",
        kind: ExportStepKind::Tool(ToolStep::DesktopShaders),
    };
    const MATGEN_MOBILE_STEP: ExportStep = ExportStep {
        key: "matgen_mobile",
        label: "Compiling mobile shaders",
        kind: ExportStepKind::Tool(ToolStep::MobileShaders),
    };
    const PACK_STEP: ExportStep = ExportStep {
        key: "pack",
        label: "Packing textures & bundle",
        kind: ExportStepKind::Tool(ToolStep::Pack),
    };
    const FIRST_FRAME_STEP: ExportStep = ExportStep {
        key: "first_frame",
        label: "First frame",
        kind: ExportStepKind::FirstFrame,
    };
}

#[godot_api]
impl SkExportJob {
    #[func]
    pub fn start(dir: GString, #[opt(default = "")] bundle_path: GString) -> Gd<SkExportJob> {
        Self::start_with_bindings(&dir, &bundle_path, &VarDictionary::new())
    }

    #[func]
    pub fn poll(&self) -> VarDictionary {
        let progress = self.progress.lock().clone();
        let steps = Self::EXPORT_STEPS;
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
        self.stop();
    }
}
