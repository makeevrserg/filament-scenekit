use crate::api::SceneStore;
use crate::model::{PrepareError, PrepareRequest, PreparedScene};
use sk_core::process::api::ToolRunner;
use sk_godot_export::model::ToolResolution;
use sk_godot_renderer::api::RendererLoader;
use sk_matgen::material::model::{CompilePreset, CompileRequest, MatcCompiler};
use sk_matgen::material::util::{compile_cached_materials, format_compile_report};
use std::sync::Arc;

pub(crate) struct PrepareSceneUseCase {
    loader: Arc<dyn RendererLoader>,
    store: Arc<dyn SceneStore>,
    runner: Arc<dyn ToolRunner>,
}

impl PrepareSceneUseCase {
    pub(crate) fn new(
        loader: Arc<dyn RendererLoader>,
        store: Arc<dyn SceneStore>,
        runner: Arc<dyn ToolRunner>,
    ) -> Self {
        Self {
            loader,
            store,
            runner,
        }
    }

    pub(crate) fn invoke(&self, request: &PrepareRequest) -> Result<PreparedScene, PrepareError> {
        let renderer = self.loader.load_renderer(&request.renderer_library)?;
        let compiler = match &request.compiler {
            ToolResolution::Found { path } => path.clone(),
            ToolResolution::Missing { message } => {
                return Err(PrepareError::CompilerMissing {
                    message: message.clone(),
                });
            }
        };
        let folder = self.store.write_scene(&request.source, &request.cancel)?;
        let flags = CompilePreset::Desktop
            .as_flags()
            .iter()
            .chain(Self::BACKEND_FLAGS)
            .map(|flag| (*flag).to_owned())
            .collect();
        let compile_request = CompileRequest {
            manifest: folder.as_path().join("manifest.json"),
            out_dir: folder.as_path().join("materials"),
            compiler: Some(MatcCompiler {
                path: compiler,
                flags,
            }),
        };
        let report = compile_cached_materials(
            &compile_request,
            &self.store.resolve_material_cache(),
            self.runner.as_ref(),
            &request.cancel,
        )?;
        if report.failed > 0 {
            return Err(PrepareError::Materials {
                message: format_compile_report(&report),
            });
        }
        let cleanup = self.store.remove_unused_files();
        Ok(PreparedScene {
            generation: request.generation,
            renderer,
            folder,
            cleanup_warning: cleanup.err().map(|error| error.to_string()),
        })
    }

    const BACKEND_FLAGS: &'static [&'static str] = if cfg!(target_os = "macos") {
        &[]
    } else {
        &["-a", "vulkan"]
    };
}
