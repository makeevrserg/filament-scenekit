use crate::astc::model::{AstcBlockSize, AstcError, PsnrScore};
use crate::pixel::model::Rgba8;
use crate::pixel::util::BYTES_PER_PIXEL;

const IDENTIFIER: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];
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
const BLOCK_BYTES: u64 = 16;
const MAX_PSNR: f64 = 100.0;
const CHANNEL_MAX: f64 = 255.0;

fn read_u32(bytes: &[u8], at: usize) -> Result<u32, AstcError> {
    let field = bytes.get(at..at + 4).ok_or(AstcError::Truncated)?;
    Ok(u32::from_le_bytes([field[0], field[1], field[2], field[3]]))
}

fn read_u64(bytes: &[u8], at: usize) -> Result<u64, AstcError> {
    let field = bytes.get(at..at + 8).ok_or(AstcError::Truncated)?;
    Ok(u64::from_le_bytes([
        field[0], field[1], field[2], field[3], field[4], field[5], field[6], field[7],
    ]))
}

fn compute_decibels(mean_squared_error: f64) -> f64 {
    if mean_squared_error == 0.0 {
        return MAX_PSNR;
    }
    let ratio = CHANNEL_MAX * CHANNEL_MAX / mean_squared_error;
    let decibels = 10.0 * ratio.log10();
    decibels.min(MAX_PSNR)
}

pub(crate) fn verify_astc_layout(
    bytes: &[u8],
    width: u32,
    height: u32,
    is_srgb: bool,
    block_size: AstcBlockSize,
) -> Result<(), AstcError> {
    if !bytes.starts_with(&IDENTIFIER) {
        return Err(AstcError::NotKtx2);
    }
    let expected_format = block_size.vk_format(is_srgb);
    let levels = read_u32(bytes, LEVEL_COUNT_AT)?;
    let expected_levels = u32::BITS - width.max(height).leading_zeros();
    let matches = width > 0
        && height > 0
        && read_u32(bytes, VK_FORMAT_AT)? == expected_format
        && read_u32(bytes, WIDTH_AT)? == width
        && read_u32(bytes, HEIGHT_AT)? == height
        && read_u32(bytes, DEPTH_AT)? == 0
        && read_u32(bytes, LAYER_COUNT_AT)? <= 1
        && read_u32(bytes, FACE_COUNT_AT)? == 1
        && read_u32(bytes, SUPERCOMPRESSION_AT)? == 0
        && levels == expected_levels;
    if !matches {
        return Err(AstcError::InvalidHeader {
            width,
            height,
            block_size: block_size.label(),
            expected_levels,
        });
    }
    let block_edge = block_size.edge();
    for level in 0..levels {
        let entry = LEVEL_INDEX_AT + level as usize * LEVEL_INDEX_BYTES;
        let offset = read_u64(bytes, entry)?;
        let length = read_u64(bytes, entry + 8)?;
        let level_width = width >> level;
        let level_height = height >> level;
        let blocks_x = u64::from(level_width.max(1).div_ceil(block_edge));
        let blocks_y = u64::from(level_height.max(1).div_ceil(block_edge));
        let expected_length = blocks_x * blocks_y * BLOCK_BYTES;
        let is_out_of_bounds = offset
            .checked_add(length)
            .is_none_or(|end| end > bytes.len() as u64);
        if length != expected_length || is_out_of_bounds {
            return Err(AstcError::InvalidLevel { level });
        }
    }
    Ok(())
}

fn compute_channel_sq_diff(
    original: &[u8; BYTES_PER_PIXEL],
    restored: &[u8; BYTES_PER_PIXEL],
    channel: usize,
) -> u64 {
    u64::from(original[channel].abs_diff(restored[channel])).pow(2)
}

pub(crate) fn compute_psnr(source: &Rgba8, decoded: &Rgba8) -> Result<PsnrScore, AstcError> {
    if source.width != decoded.width || source.height != decoded.height {
        return Err(AstcError::DecodedSizeMismatch {
            decoded_width: decoded.width,
            decoded_height: decoded.height,
            source_width: source.width,
            source_height: source.height,
        });
    }
    let (source_pixels, _) = source.pixels.as_chunks::<BYTES_PER_PIXEL>();
    let (decoded_pixels, _) = decoded.pixels.as_chunks::<BYTES_PER_PIXEL>();
    let [color, alpha] = source_pixels.iter().zip(decoded_pixels).fold(
        [0u64, 0u64],
        |[color_sum, alpha_sum], (original, restored)| {
            let red = compute_channel_sq_diff(original, restored, 0);
            let green = compute_channel_sq_diff(original, restored, 1);
            let blue = compute_channel_sq_diff(original, restored, 2);
            let alpha_diff = compute_channel_sq_diff(original, restored, 3);
            [color_sum + red + green + blue, alpha_sum + alpha_diff]
        },
    );
    let count = (source.width as u64 * source.height as u64) as f64;
    let alpha_psnr = source
        .has_alpha()
        .then(|| compute_decibels(alpha as f64 / count));
    Ok(PsnrScore {
        rgb: compute_decibels(color as f64 / (count * 3.0)),
        alpha: alpha_psnr,
    })
}
