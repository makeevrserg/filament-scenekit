use std::path::{Path, PathBuf};
use std::process::Command;

use crate::pixels::{self, BYTES_PER_PIXEL, Rgba8};

const IDENTIFIER: [u8; 12] = [0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A];
const VK_FORMAT_ASTC_4X4_UNORM: u32 = 157;
const VK_FORMAT_ASTC_4X4_SRGB: u32 = 158;
const VK_FORMAT_AT: usize = 12;
const WIDTH_AT: usize = 20;
const HEIGHT_AT: usize = 24;
const DEPTH_AT: usize = 28;
const LAYER_COUNT_AT: usize = 32;
const FACE_COUNT_AT: usize = 36;
const LEVEL_COUNT_AT: usize = 40;
const SUPERCOMPRESSION_AT: usize = 44;
const LEVEL_INDEX_AT: usize = 80;
const LEVEL_INDEX_BYTES: usize = 24;
const BLOCK_EDGE: u32 = 4;
const BLOCK_BYTES: u64 = 16;
const EFFORT: &str = "6";
const UNPACK_ASTC_RGBA_FORMAT: &str = "10";
const SOURCE_FILE: &str = "source.png";
const ENCODED_FILE: &str = "astc.ktx2";
const DECODED_LEVEL_0_FILE: &str = "astc_unpacked_rgba_ASTC_LDR_4X4_RGBA_level_0_face_0_layer_0000.png";
const MAX_PSNR: f64 = 100.0;
const CHANNEL_MAX: f64 = 255.0;

pub(crate) struct Basisu {
    path: PathBuf,
}

pub(crate) struct AstcTexture {
    pub bytes: Vec<u8>,
    pub rgb_psnr: f64,
    pub alpha_psnr: Option<f64>,
}

impl Basisu {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub(crate) fn encode(&self, image: &Rgba8, is_srgb: bool, work: &Path) -> Result<AstcTexture, String> {
        std::fs::create_dir_all(work).map_err(|error| format!("{}: {error}", work.display()))?;
        std::fs::write(work.join(SOURCE_FILE), pixels::encode_png(image)?).map_err(|error| error.to_string())?;
        let color_space = if is_srgb { "-srgb" } else { "-linear" };
        self.run(
            work,
            &[SOURCE_FILE, "-ldr_4x4", "-mipmap", "-mip_filter", "box", "-ktx2", "-ktx2_no_zstandard", color_space, "-effort", EFFORT, "-quiet", "-output_file", ENCODED_FILE],
        )?;
        let encoded = work.join(ENCODED_FILE);
        let bytes = std::fs::read(&encoded).map_err(|error| format!("{}: {error}", encoded.display()))?;
        check_layout(&bytes, image.width, image.height, is_srgb)?;
        self.run(work, &["-unpack", "-no_ktx", "-format_only", UNPACK_ASTC_RGBA_FORMAT, ENCODED_FILE])?;
        let decoded_path = work.join(DECODED_LEVEL_0_FILE);
        let decoded_bytes = std::fs::read(&decoded_path).map_err(|error| format!("{}: {error}", decoded_path.display()))?;
        let decoded = pixels::decode_png(&decoded_bytes)?;
        let (rgb_psnr, alpha_psnr) = psnr(image, &decoded)?;
        Ok(AstcTexture { bytes, rgb_psnr, alpha_psnr })
    }

    fn run(&self, work: &Path, arguments: &[&str]) -> Result<(), String> {
        let output = Command::new(&self.path)
            .args(arguments)
            .current_dir(work)
            .output()
            .map_err(|error| format!("cannot run {}: {error}", self.path.display()))?;
        if output.status.success() {
            return Ok(());
        }
        let log = String::from_utf8_lossy(&output.stdout);
        let tail: Vec<&str> = log.lines().rev().take(5).collect();
        Err(format!("basisu {} failed: {}", arguments.join(" "), tail.into_iter().rev().collect::<Vec<_>>().join(" | ")))
    }
}

fn check_layout(bytes: &[u8], width: u32, height: u32, is_srgb: bool) -> Result<(), String> {
    let word = |at: usize| -> Result<u32, String> {
        let field = bytes.get(at..at + 4).ok_or("ASTC KTX2 is truncated")?;
        Ok(u32::from_le_bytes([field[0], field[1], field[2], field[3]]))
    };
    let long = |at: usize| -> Result<u64, String> {
        let field = bytes.get(at..at + 8).ok_or("ASTC KTX2 is truncated")?;
        Ok(u64::from_le_bytes([field[0], field[1], field[2], field[3], field[4], field[5], field[6], field[7]]))
    };
    if !bytes.starts_with(&IDENTIFIER) {
        return Err("basisu wrote something that is not KTX2".to_string());
    }
    let expected_format = if is_srgb { VK_FORMAT_ASTC_4X4_SRGB } else { VK_FORMAT_ASTC_4X4_UNORM };
    let levels = word(LEVEL_COUNT_AT)?;
    let expected_levels = u32::BITS - width.max(height).leading_zeros();
    let matches = word(VK_FORMAT_AT)? == expected_format
        && word(WIDTH_AT)? == width
        && word(HEIGHT_AT)? == height
        && word(DEPTH_AT)? == 0
        && word(LAYER_COUNT_AT)? <= 1
        && word(FACE_COUNT_AT)? == 1
        && word(SUPERCOMPRESSION_AT)? == 0
        && levels == expected_levels;
    if !matches {
        return Err(format!("ASTC KTX2 header does not describe a {width}x{height} 4x4 texture with {expected_levels} levels"));
    }
    for level in 0..levels {
        let entry = LEVEL_INDEX_AT + level as usize * LEVEL_INDEX_BYTES;
        let (offset, length) = (long(entry)?, long(entry + 8)?);
        let blocks = u64::from((width >> level).max(1).div_ceil(BLOCK_EDGE)) * u64::from((height >> level).max(1).div_ceil(BLOCK_EDGE));
        if length != blocks * BLOCK_BYTES || offset + length > bytes.len() as u64 {
            return Err(format!("ASTC KTX2 level {level} has an unexpected size or range"));
        }
    }
    Ok(())
}

fn psnr(source: &Rgba8, decoded: &Rgba8) -> Result<(f64, Option<f64>), String> {
    if source.width != decoded.width || source.height != decoded.height {
        return Err(format!("decoded ASTC is {}x{}, the source is {}x{}", decoded.width, decoded.height, source.width, source.height));
    }
    let mut color = 0u64;
    let mut alpha = 0u64;
    for (original, restored) in source.pixels.chunks_exact(BYTES_PER_PIXEL).zip(decoded.pixels.chunks_exact(BYTES_PER_PIXEL)) {
        let delta = |channel: usize| u64::from(original[channel].abs_diff(restored[channel])).pow(2);
        color += delta(0) + delta(1) + delta(2);
        alpha += delta(3);
    }
    let count = (source.width as u64 * source.height as u64) as f64;
    let alpha_psnr = source.has_alpha().then(|| decibels(alpha as f64 / count));
    Ok((decibels(color as f64 / (count * 3.0)), alpha_psnr))
}

fn decibels(mean_squared_error: f64) -> f64 {
    if mean_squared_error == 0.0 { MAX_PSNR } else { (10.0 * (CHANNEL_MAX * CHANNEL_MAX / mean_squared_error).log10()).min(MAX_PSNR) }
}
