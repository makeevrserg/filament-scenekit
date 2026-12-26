use crate::api::FrameSurface;
use crate::file::FileSceneStore;
use crate::godot::{EditorFrameSurface, RunFrameSurface};
use crate::memory::PreviewChannels;
use crate::model::FilamentStartError;
use crate::object::FilamentPreview;
use crate::usecase::PrepareSceneUseCase;
use crate::util::resolve_cache_root;
use crate::worker::{PrepareWorker, RenderWorker};
use godot::classes::{Engine, Node3D, Os, ProjectSettings};
use godot::obj::{Gd, Singleton};
use sk_core::process::system::SystemToolRunner;
use sk_godot_export::scope::TaskScope;
use sk_godot_export::usecase::ResolveExportToolUseCase;
use sk_godot_renderer::system::SystemRendererLoader;
use std::sync::Arc;

pub struct FilamentModule {
    pub preview: FilamentPreview,
}

impl FilamentModule {
    pub fn new(scene: &Gd<Node3D>, jobs: &TaskScope) -> Result<Self, FilamentStartError> {
        let surface: Box<dyn FrameSurface> = if Engine::singleton().is_editor_hint() {
            Box::new(EditorFrameSurface::open(scene.clone())?)
        } else {
            Box::new(RunFrameSurface::open(scene.clone())?)
        };
        let resolve_tool =
            ResolveExportToolUseCase::new(ProjectSettings::singleton(), Os::singleton());
        let prepare_scene = PrepareSceneUseCase::new(
            Arc::new(SystemRendererLoader),
            Arc::new(FileSceneStore::new(resolve_cache_root())),
            Arc::new(SystemToolRunner),
        );
        let channels = PreviewChannels::new();
        let prepare_worker = PrepareWorker::new(
            prepare_scene,
            Arc::clone(&channels.prepare_requests),
            Arc::clone(&channels.prepare_results),
            Arc::clone(&channels.cancel),
        );
        let render_worker = RenderWorker::new(
            Arc::clone(&channels.render_requests),
            Arc::clone(&channels.render_outputs),
            Arc::clone(&channels.cancel),
        );
        let cancel = Arc::clone(&channels.cancel);
        let preview = FilamentPreview::new(surface, resolve_tool, channels);
        jobs.spawn(Arc::clone(&cancel), move || prepare_worker.run())?;
        jobs.spawn(cancel, move || render_worker.run())?;
        Ok(Self { preview })
    }
}
