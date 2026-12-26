use crate::api::FrameSurface;
use crate::godot::{EditorFrameSurface, ViewportClaim};
use crate::memory::{PreviewChannels, TextureCache};
use crate::model::{
    PrepareRequest, PreparedScene, RenderFailure, RenderRequest, RenderWarning, RendererStatus,
    SceneCommand, SurfaceView,
};
use crate::util::{append_command, read_scene_source};
use godot::builtin::VarDictionary;
use godot::classes::{Engine, Node, Node3D};
use godot::global::godot_warn;
use godot::obj::{Gd, Singleton};
use sk_godot_export::usecase::ResolveExportToolUseCase;
use sk_godot_export::util::read_current_bindings;
use sk_godot_renderer::util::resolve_renderer_library;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub struct FilamentPreview {
    surface: Box<dyn FrameSurface>,
    resolve_tool: ResolveExportToolUseCase,
    channels: PreviewChannels,
    textures: TextureCache,
    prepare_cancel: Arc<AtomicBool>,
    generation: u64,
    is_preparing: bool,
    new_commands: Vec<SceneCommand>,
    next_scene_commands: Vec<SceneCommand>,
    view: Option<SurfaceView>,
    status: RendererStatus,
}

impl FilamentPreview {
    pub(crate) fn new(
        surface: Box<dyn FrameSurface>,
        resolve_tool: ResolveExportToolUseCase,
        channels: PreviewChannels,
    ) -> Self {
        Self {
            surface,
            resolve_tool,
            channels,
            textures: TextureCache::new(),
            prepare_cancel: Arc::new(AtomicBool::new(false)),
            generation: 0,
            is_preparing: false,
            new_commands: Vec::new(),
            next_scene_commands: Vec::new(),
            view: None,
            status: RendererStatus::Preparing,
        }
    }

    fn add_command(&mut self, command: SceneCommand) {
        if self.is_preparing {
            let earlier = std::mem::take(&mut self.next_scene_commands);
            self.next_scene_commands = append_command(earlier, command.clone());
        }
        let earlier = std::mem::take(&mut self.new_commands);
        self.new_commands = append_command(earlier, command);
    }

    fn show_failure(&mut self, reason: String) {
        self.surface.hide_frame();
        let failed = RendererStatus::Failed { reason };
        if self.status == failed {
            return;
        }
        if let RendererStatus::Failed { reason } = &failed {
            godot_warn!("Filament renderer: {reason}");
        }
        self.status = failed;
    }

    fn open_prepared(&mut self, scene: PreparedScene) {
        if matches!(self.status, RendererStatus::Failed { .. }) {
            self.status = RendererStatus::Preparing;
        }
        if let Some(warning) = &scene.cleanup_warning {
            godot_warn!("Filament preview cache: {warning}");
        }
        self.new_commands.clear();
        let request = RenderRequest {
            scene: Some(scene),
            commands: std::mem::take(&mut self.next_scene_commands),
            view: self.view,
            should_draw: self.view.is_some(),
        };
        self.channels.render_requests.post(|earlier| match earlier {
            Some(earlier) => earlier.append(request),
            None => request,
        });
    }

    fn receive_prepared(&mut self) {
        let Some(result) = self.channels.prepare_results.take() else {
            return;
        };
        if result.generation != self.generation {
            return;
        }
        self.is_preparing = false;
        match result.outcome {
            Ok(scene) => self.open_prepared(scene),
            Err(error) => self.show_failure(error.to_string()),
        }
    }

    fn receive_output(&mut self) {
        let Some(output) = self.channels.render_outputs.take() else {
            return;
        };
        let generation = self.generation;
        let is_current = |warning: &RenderWarning| warning.generation == generation;
        for warning in output.warnings.into_iter().filter(is_current) {
            godot_warn!("Filament renderer: {}", warning.message);
        }
        let is_current = |failure: &RenderFailure| failure.generation == generation;
        if let Some(failure) = output.failure.filter(is_current) {
            self.show_failure(failure.message);
        }
        let Some(rendered) = output.frame else {
            return;
        };
        let is_current = rendered.generation == self.generation;
        if is_current {
            self.status = RendererStatus::Showing;
        }
        if is_current || self.status == RendererStatus::Updating {
            self.surface.show_frame(&rendered.frame);
        }
    }

    fn send_changes(&mut self) {
        let view = self.surface.find_view();
        let is_view_changed = view.is_some() && view != self.view;
        self.view = view;
        if !is_view_changed && self.new_commands.is_empty() {
            return;
        }
        let request = RenderRequest {
            scene: None,
            commands: std::mem::take(&mut self.new_commands),
            view,
            should_draw: view.is_some(),
        };
        self.channels.render_requests.post(|earlier| match earlier {
            Some(earlier) => earlier.append(request),
            None => request,
        });
    }

    pub fn rebuild(&mut self, built: &VarDictionary, binding_values: &VarDictionary) {
        self.prepare_cancel.store(true, Ordering::Relaxed);
        self.prepare_cancel = Arc::new(AtomicBool::new(false));
        self.generation += 1;
        let source = match read_scene_source(built, &mut self.textures) {
            Ok(source) => source,
            Err(error) => {
                self.is_preparing = false;
                self.show_failure(error.to_string());
                return;
            }
        };
        self.is_preparing = true;
        self.status = match self.status {
            RendererStatus::Showing | RendererStatus::Updating => RendererStatus::Updating,
            _ => RendererStatus::Preparing,
        };
        self.next_scene_commands = read_current_bindings(binding_values)
            .into_iter()
            .map(|binding| SceneCommand::SetBinding {
                id: binding.id,
                value: binding.value,
            })
            .collect();
        self.next_scene_commands.push(SceneCommand::Advance {
            elapsed: Duration::ZERO,
        });
        let request = PrepareRequest {
            generation: self.generation,
            source,
            compiler: self.resolve_tool.invoke("matc"),
            renderer_library: resolve_renderer_library(),
            cancel: Arc::clone(&self.prepare_cancel),
        };
        self.channels.prepare_requests.post(|_| request);
    }

    pub fn set_bindings(&mut self, binding_values: &VarDictionary) {
        for binding in read_current_bindings(binding_values) {
            self.add_command(SceneCommand::SetBinding {
                id: binding.id,
                value: binding.value,
            });
        }
    }

    pub fn fire_trigger(&mut self, id: String) {
        self.add_command(SceneCommand::FireTrigger { id });
    }

    pub fn advance(&mut self, elapsed: Duration) {
        self.add_command(SceneCommand::Advance { elapsed });
    }

    pub fn update(&mut self) {
        self.receive_output();
        self.receive_prepared();
        self.send_changes();
    }

    pub fn is_drawing(&self) -> bool {
        matches!(
            self.status,
            RendererStatus::Showing | RendererStatus::Updating
        )
    }

    pub fn read_status(&self) -> &RendererStatus {
        &self.status
    }

    pub fn is_viewport_free(scene: &Gd<Node3D>) -> bool {
        let viewport = if Engine::singleton().is_editor_hint() {
            EditorFrameSurface::find_viewport().map(Gd::upcast::<Node>)
        } else {
            scene.get_viewport().map(Gd::upcast::<Node>)
        };
        viewport.is_some_and(|viewport| ViewportClaim::find_owner(&viewport).is_none())
    }
}

impl Drop for FilamentPreview {
    fn drop(&mut self) {
        self.channels.cancel.store(true, Ordering::Relaxed);
        self.prepare_cancel.store(true, Ordering::Relaxed);
    }
}
