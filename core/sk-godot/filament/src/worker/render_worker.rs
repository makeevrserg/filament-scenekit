use crate::api::SceneFolder;
use crate::memory::Mailbox;
use crate::model::{
    PreparedScene, RenderFailure, RenderOutput, RenderRequest, RenderWarning, RenderedFrame,
    SceneCommand, SurfaceView,
};
use sk_godot_renderer::api::LoadedScene;
use sk_godot_renderer::model::RendererError;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub(crate) struct RenderWorker {
    requests: Arc<Mailbox<RenderRequest>>,
    outputs: Arc<Mailbox<RenderOutput>>,
    cancel: Arc<AtomicBool>,
    scene: Option<OpenScene>,
    view: Option<SurfaceView>,
    is_stale: bool,
}

impl RenderWorker {
    pub(crate) fn new(
        requests: Arc<Mailbox<RenderRequest>>,
        outputs: Arc<Mailbox<RenderOutput>>,
        cancel: Arc<AtomicBool>,
    ) -> Self {
        Self {
            requests,
            outputs,
            cancel,
            scene: None,
            view: None,
            is_stale: false,
        }
    }

    fn open_scene(prepared: PreparedScene) -> Result<OpenScene, RendererError> {
        let PreparedScene {
            generation,
            renderer,
            folder,
            ..
        } = prepared;
        let loaded = renderer.open_scene(folder.as_path())?;
        Ok(OpenScene {
            loaded,
            generation,
            _folder: folder,
        })
    }

    fn advance_scene(
        &self,
        loaded: &dyn LoadedScene,
        elapsed: Duration,
    ) -> Result<(), RendererError> {
        let mut rest = elapsed;
        loop {
            let step = rest.min(Self::LONGEST_STEP);
            loaded.advance(step)?;
            rest = rest.saturating_sub(step);
            if rest.is_zero() || self.cancel.load(Ordering::Relaxed) {
                return Ok(());
            }
        }
    }

    fn run_command(
        &self,
        loaded: &dyn LoadedScene,
        command: &SceneCommand,
    ) -> Result<(), RendererError> {
        match command {
            SceneCommand::SetBinding { id, value } => loaded.set_binding(id, value),
            SceneCommand::FireTrigger { id } => loaded.fire_trigger(id),
            SceneCommand::Advance { elapsed } => self.advance_scene(loaded, *elapsed),
        }
    }

    fn draw_request(&mut self, request: RenderRequest) -> Result<RenderOutput, RendererError> {
        let mut output = RenderOutput {
            frame: None,
            failure: None,
            warnings: Vec::new(),
        };
        self.is_stale |= request.scene.is_some() || request.view.is_some();
        self.view = request.view.or(self.view);
        if let Some(prepared) = request.scene {
            self.scene = None;
            self.scene = Some(Self::open_scene(prepared)?);
        }
        let Some(scene) = &self.scene else {
            return Ok(output);
        };
        let loaded = scene.loaded.as_ref();
        self.is_stale |= !request.commands.is_empty();
        for command in &request.commands {
            if self.cancel.load(Ordering::Relaxed) {
                return Ok(output);
            }
            if let Err(error) = self.run_command(loaded, command) {
                output.warnings.push(RenderWarning {
                    generation: scene.generation,
                    message: error.to_string(),
                });
            }
        }
        let Some(view) = self.view.filter(|_| request.should_draw && self.is_stale) else {
            return Ok(output);
        };
        loaded.set_camera(&view.camera)?;
        let frame = loaded.render_frame(view.size)?;
        output.frame = Some(RenderedFrame {
            generation: scene.generation,
            frame,
        });
        self.is_stale = false;
        Ok(output)
    }

    pub(crate) fn run(mut self) {
        while !self.cancel.load(Ordering::Relaxed) {
            let Some(request) = self.requests.wait(Self::WAIT_LIMIT) else {
                continue;
            };
            let requested = request.scene.as_ref().map(|scene| scene.generation);
            let opened = self.scene.as_ref().map(|scene| scene.generation);
            let generation = requested.or(opened).unwrap_or_default();
            let build_failure = |error: RendererError| RenderOutput {
                frame: None,
                failure: Some(RenderFailure {
                    generation,
                    message: error.to_string(),
                }),
                warnings: Vec::new(),
            };
            let output = self.draw_request(request).unwrap_or_else(build_failure);
            self.outputs.post(|earlier| match earlier {
                Some(earlier) => earlier.append(output),
                None => output,
            });
        }
    }

    const LONGEST_STEP: Duration = Duration::from_nanos(16_666_667);
    const WAIT_LIMIT: Duration = Duration::from_millis(250);
}

struct OpenScene {
    loaded: Box<dyn LoadedScene>,
    generation: u64,
    _folder: Box<dyn SceneFolder>,
}
