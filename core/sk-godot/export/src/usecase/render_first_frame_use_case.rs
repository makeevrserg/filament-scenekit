use crate::model::{ExportJobRequest, ExportStepOutcome, FirstFrameError};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ExtendedColorType, ImageBuffer, Rgba};
use sk_godot_renderer::api::{RendererLoader, SceneRenderer};
use sk_godot_renderer::model::{Frame, FrameSize};
use std::error::Error as StdError;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tempfile::Builder;

pub(crate) struct RenderFirstFrameUseCase<'a> {
    loader: &'a dyn RendererLoader,
}

impl<'a> RenderFirstFrameUseCase<'a> {
    pub(crate) fn new(loader: &'a dyn RendererLoader) -> Self {
        Self { loader }
    }

    fn build_skipped(reason: &str) -> ExportStepOutcome {
        ExportStepOutcome::Finished {
            code: 0,
            output: format!("no picture: {reason}"),
        }
    }

    fn encode_picture(frame: Frame) -> Result<Vec<u8>, FirstFrameError> {
        let FrameSize { width, height } = frame.size;
        let pixels = ImageBuffer::<Rgba<u8>, _>::from_raw(width, height, frame.rgba);
        let picture = pixels
            .map(|pixels| DynamicImage::ImageRgba8(pixels).into_rgb8())
            .ok_or_else(|| FirstFrameError::Encode {
                source: "the frame has a wrong size".into(),
            })?;
        let mut jpeg = Vec::new();
        JpegEncoder::new_with_quality(&mut jpeg, Self::JPEG_QUALITY)
            .encode(&picture, width, height, ExtendedColorType::Rgb8)
            .map_err(|error| FirstFrameError::Encode {
                source: Box::new(error),
            })?;
        Ok(jpeg)
    }

    fn build_write_error(
        path: &Path,
        source: impl StdError + Send + Sync + 'static,
    ) -> FirstFrameError {
        FirstFrameError::Write {
            path: path.to_path_buf(),
            source: Box::new(source),
        }
    }

    fn write_picture(jpeg: &[u8], bundle: &Path, picture: &Path) -> Result<(), FirstFrameError> {
        let folder = picture.parent().unwrap_or(Path::new(""));
        let permissions = fs::metadata(bundle)
            .map_err(|error| Self::build_write_error(bundle, error))?
            .permissions();
        let mut file = Builder::new()
            .prefix(".first-frame-")
            .suffix(".tmp")
            .tempfile_in(folder)
            .map_err(|error| Self::build_write_error(picture, error))?;
        file.write_all(jpeg)
            .and_then(|()| file.as_file().set_permissions(permissions))
            .map_err(|error| Self::build_write_error(picture, error))?;
        file.persist(picture)
            .map_err(|error| Self::build_write_error(picture, error.error))?;
        Ok(())
    }

    fn save_first_frame(
        renderer: &dyn SceneRenderer,
        request: &ExportJobRequest,
        bundle: &Path,
        cancel: &AtomicBool,
    ) -> Result<ExportStepOutcome, FirstFrameError> {
        if cancel.load(Ordering::Relaxed) {
            return Ok(ExportStepOutcome::Cancelled);
        }
        let scene = renderer.open_scene(&request.dir)?;
        for binding in &request.bindings {
            if cancel.load(Ordering::Relaxed) {
                return Ok(ExportStepOutcome::Cancelled);
            }
            scene.set_binding(&binding.id, &binding.value)?;
        }
        if cancel.load(Ordering::Relaxed) {
            return Ok(ExportStepOutcome::Cancelled);
        }
        scene.advance(Duration::ZERO)?;
        if cancel.load(Ordering::Relaxed) {
            return Ok(ExportStepOutcome::Cancelled);
        }
        let frame = scene.render_frame(Self::FRAME_SIZE)?;
        if cancel.load(Ordering::Relaxed) {
            return Ok(ExportStepOutcome::Cancelled);
        }
        let jpeg = Self::encode_picture(frame)?;
        if cancel.load(Ordering::Relaxed) {
            return Ok(ExportStepOutcome::Cancelled);
        }
        let picture = bundle.with_extension("jpg");
        Self::write_picture(&jpeg, bundle, &picture)?;
        Ok(ExportStepOutcome::Finished {
            code: 0,
            output: format!("picture: {}", picture.display()),
        })
    }

    pub(crate) fn invoke(
        &self,
        request: &ExportJobRequest,
        cancel: &AtomicBool,
    ) -> ExportStepOutcome {
        let Some(bundle) = &request.bundle_path else {
            return Self::build_skipped("the export writes no .sks bundle");
        };
        if cancel.load(Ordering::Relaxed) {
            return ExportStepOutcome::Cancelled;
        }
        let renderer = match self.loader.load_renderer(&request.renderer_library) {
            Ok(renderer) => renderer,
            Err(error) => return Self::build_skipped(&error.to_string()),
        };
        Self::save_first_frame(renderer.as_ref(), request, bundle, cancel).unwrap_or_else(
            |error| ExportStepOutcome::Finished {
                code: 1,
                output: error.to_string(),
            },
        )
    }

    const FRAME_SIZE: FrameSize = FrameSize {
        width: 1206,
        height: 2622,
    };
    const JPEG_QUALITY: u8 = 95;
}
