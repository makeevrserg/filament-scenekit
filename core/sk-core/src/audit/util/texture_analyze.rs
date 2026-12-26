use crate::audit::model::{GradientAxis, TextureFinding};
use std::collections::HashSet;

const BYTES_PER_PIXEL: usize = 4;
const CHANNEL_TOLERANCE: u8 = 2;
const SOLID_MIN_DIM: u32 = 16;
const GRADIENT_MIN_DIM: u32 = 32;
const GRADIENT_LUT_THICKNESS: u32 = 4;
const GRADIENT_LUT_MAX_LENGTH: u32 = 256;
const OPAQUE_ALPHA_MIN_PIXELS: u64 = 256 * 256;
const LOW_DETAIL_MIN_EDGE: u32 = 1024;
const LOW_DETAIL_MIN_PIXELS: u64 = 512 * 512;
const LOW_DETAIL_MIN_TARGET: u32 = 256;
const MAX_FLAT_COLORS: usize = 128;

fn is_pixel_close(left: &[u8; 4], right: &[u8; 4]) -> bool {
    left[0].abs_diff(right[0]) <= CHANNEL_TOLERANCE
        && left[1].abs_diff(right[1]) <= CHANNEL_TOLERANCE
        && left[2].abs_diff(right[2]) <= CHANNEL_TOLERANCE
        && left[3].abs_diff(right[3]) <= CHANNEL_TOLERANCE
}

fn is_solid_color(pixels: &[[u8; 4]]) -> bool {
    let Some(first) = pixels.first() else {
        return false;
    };
    pixels.iter().all(|pixel| is_pixel_close(pixel, first))
}

fn is_vertical_gradient(pixels: &[[u8; 4]], width: usize, height: usize) -> bool {
    for row in 0..height {
        let start = row * width;
        let row_pixels = &pixels[start..start + width];
        let Some(first) = row_pixels.first() else {
            return false;
        };
        if !row_pixels.iter().all(|pixel| is_pixel_close(pixel, first)) {
            return false;
        }
    }
    true
}

fn is_horizontal_gradient(pixels: &[[u8; 4]], width: usize, height: usize) -> bool {
    let first_row = &pixels[..width];
    for row in 1..height {
        let start = row * width;
        let row_pixels = &pixels[start..start + width];
        let is_matching = row_pixels
            .iter()
            .zip(first_row)
            .all(|(pixel, reference)| is_pixel_close(pixel, reference));
        if !is_matching {
            return false;
        }
    }
    true
}

fn is_fully_opaque(pixels: &[[u8; 4]]) -> bool {
    pixels.iter().all(|pixel| pixel[3] == u8::MAX)
}

fn count_flat_colors_bounded(pixels: &[[u8; 4]], limit: usize) -> Option<usize> {
    let mut colors = HashSet::with_capacity(limit + 1);
    for pixel in pixels {
        let quantized = (u32::from(pixel[0] >> 2) << 12)
            | (u32::from(pixel[1] >> 2) << 6)
            | u32::from(pixel[2] >> 2);
        colors.insert(quantized);
        if colors.len() > limit {
            return None;
        }
    }
    Some(colors.len())
}

fn compute_savings_factor(width: u32, height: u32, suggested_w: u32, suggested_h: u32) -> u32 {
    let current = u64::from(width) * u64::from(height);
    let suggested = (u64::from(suggested_w) * u64::from(suggested_h)).max(1);
    let factor = current / suggested;
    u32::try_from(factor).unwrap_or(u32::MAX).max(2)
}

fn find_gradient_1d(pixels: &[[u8; 4]], width: u32, height: u32) -> Option<TextureFinding> {
    if width < GRADIENT_MIN_DIM || height < GRADIENT_MIN_DIM {
        return None;
    }
    let w = width as usize;
    let h = height as usize;
    if is_vertical_gradient(pixels, w, h) {
        let suggested_width = GRADIENT_LUT_THICKNESS;
        let suggested_height = height.clamp(GRADIENT_LUT_THICKNESS, GRADIENT_LUT_MAX_LENGTH);
        let savings_factor =
            compute_savings_factor(width, height, suggested_width, suggested_height);
        return Some(TextureFinding::Gradient1D {
            width,
            height,
            axis: GradientAxis::Vertical,
            suggested_width,
            suggested_height,
            savings_factor,
        });
    }
    if is_horizontal_gradient(pixels, w, h) {
        let suggested_width = width.clamp(GRADIENT_LUT_THICKNESS, GRADIENT_LUT_MAX_LENGTH);
        let suggested_height = GRADIENT_LUT_THICKNESS;
        let savings_factor =
            compute_savings_factor(width, height, suggested_width, suggested_height);
        return Some(TextureFinding::Gradient1D {
            width,
            height,
            axis: GradientAxis::Horizontal,
            suggested_width,
            suggested_height,
            savings_factor,
        });
    }
    None
}

pub fn analyze_rgba8_texture(
    width: u32,
    height: u32,
    rgba: &[u8],
    has_source_alpha: bool,
) -> Vec<TextureFinding> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let pixel_count = (width as usize).saturating_mul(height as usize);
    let expected_bytes = pixel_count.saturating_mul(BYTES_PER_PIXEL);
    if expected_bytes == 0 || rgba.len() < expected_bytes {
        return Vec::new();
    }
    let (pixels, _) = rgba[..expected_bytes].as_chunks::<BYTES_PER_PIXEL>();
    if width >= SOLID_MIN_DIM && height >= SOLID_MIN_DIM && is_solid_color(pixels) {
        return vec![TextureFinding::SolidColor { width, height }];
    }
    if let Some(gradient) = find_gradient_1d(pixels, width, height) {
        return vec![gradient];
    }
    let mut findings = Vec::new();
    let area = u64::from(width) * u64::from(height);
    if has_source_alpha && area >= OPAQUE_ALPHA_MIN_PIXELS && is_fully_opaque(pixels) {
        findings.push(TextureFinding::OpaqueAlpha { width, height });
    }
    let is_large = width.max(height) >= LOW_DETAIL_MIN_EDGE && area >= LOW_DETAIL_MIN_PIXELS;
    if is_large && let Some(unique_colors) = count_flat_colors_bounded(pixels, MAX_FLAT_COLORS) {
        findings.push(TextureFinding::LowDetailOversized {
            width,
            height,
            unique_colors,
            suggested_width: (width / 2).max(LOW_DETAIL_MIN_TARGET),
            suggested_height: (height / 2).max(LOW_DETAIL_MIN_TARGET),
        });
    }
    findings
}
