use crate::astc::model::{AstcError, AstcTexture, Basisu};
use crate::astc::util::{compute_psnr, verify_astc_layout};
use crate::pixel::model::Rgba8;
use crate::pixel::util::{decode_png, encode_png};
use sk_core::process::api::ToolRunner;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

fn read_work_file(path: &Path) -> Result<Vec<u8>, AstcError> {
    std::fs::read(path).map_err(|error| AstcError::Io {
        path: path.to_path_buf(),
        source: Box::new(error),
    })
}

impl Basisu {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn run(
        &self,
        work: &Path,
        arguments: &[&str],
        runner: &dyn ToolRunner,
        cancel: &AtomicBool,
    ) -> Result<(), AstcError> {
        let mut command = Command::new(&self.path);
        command.args(arguments).current_dir(work);
        let output = runner.run_tool(&mut command, cancel)?;
        if output.is_success {
            return Ok(());
        }
        let tail: Vec<&str> = output.stdout.lines().rev().take(5).collect();
        Err(AstcError::CommandFailed {
            arguments: arguments.join(" "),
            tail: tail.into_iter().rev().collect::<Vec<_>>().join(" | "),
        })
    }

    pub(crate) fn encode(
        &self,
        image: &Rgba8,
        is_srgb: bool,
        work: &Path,
        runner: &dyn ToolRunner,
        cancel: &AtomicBool,
    ) -> Result<AstcTexture, AstcError> {
        std::fs::create_dir_all(work).map_err(|error| AstcError::Io {
            path: work.to_path_buf(),
            source: Box::new(error),
        })?;
        let source_path = work.join(Self::SOURCE_FILE);
        let source_png = encode_png(image)?;
        std::fs::write(&source_path, source_png).map_err(|error| AstcError::Io {
            path: source_path,
            source: Box::new(error),
        })?;
        let color_space = if is_srgb { "-srgb" } else { "-linear" };
        self.run(
            work,
            &[
                Self::SOURCE_FILE,
                "-ldr_4x4",
                "-mipmap",
                "-mip_filter",
                "box",
                "-ktx2",
                "-ktx2_no_zstandard",
                color_space,
                "-effort",
                Self::EFFORT,
                "-quiet",
                "-output_file",
                Self::ENCODED_FILE,
            ],
            runner,
            cancel,
        )?;
        let bytes = read_work_file(&work.join(Self::ENCODED_FILE))?;
        verify_astc_layout(&bytes, image.width, image.height, is_srgb)?;
        self.run(
            work,
            &[
                "-unpack",
                "-no_ktx",
                "-format_only",
                Self::UNPACK_ASTC_RGBA_FORMAT,
                Self::ENCODED_FILE,
            ],
            runner,
            cancel,
        )?;
        let decoded_bytes = read_work_file(&work.join(Self::DECODED_LEVEL_0_FILE))?;
        let decoded = decode_png(&decoded_bytes)?;
        let score = compute_psnr(image, &decoded)?;
        Ok(AstcTexture {
            bytes,
            rgb_psnr: score.rgb,
            alpha_psnr: score.alpha,
        })
    }

    const EFFORT: &str = "6";
    const UNPACK_ASTC_RGBA_FORMAT: &str = "10";
    const SOURCE_FILE: &str = "source.png";
    const ENCODED_FILE: &str = "astc.ktx2";
    const DECODED_LEVEL_0_FILE: &str = concat!(
        "astc_unpacked_rgba_ASTC_LDR_4X4_RGBA_",
        "level_0_face_0_layer_0000.png",
    );
}
