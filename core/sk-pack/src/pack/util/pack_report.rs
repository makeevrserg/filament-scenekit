use crate::pack::model::{ColorSpace, TextureReport};

const COLOR_PSNR_TARGET: f64 = 40.0;

fn format_texture_line(texture: &TextureReport) -> String {
    let is_srgb = texture.color_space == ColorSpace::Srgb;
    let space = if is_srgb { "srgb" } else { "linear" };
    let alpha = texture
        .alpha_psnr
        .map_or(String::new(), |psnr| format!(", alpha {psnr:.1} dB"));
    let is_below_target = is_srgb && texture.rgb_psnr < COLOR_PSNR_TARGET;
    let flag = if is_below_target { " BELOW TARGET" } else { "" };
    format!(
        "  texture {} {}x{} {space}: rgba8 {} -> astc{} {} bytes, psnr {:.1} dB{alpha}{flag}",
        texture.index,
        texture.width,
        texture.height,
        texture.rgba8_bytes,
        texture.block_size.label(),
        texture.astc_bytes,
        texture.rgb_psnr
    )
}

pub(crate) fn format_texture_report(textures: &[TextureReport]) -> Vec<String> {
    let mut lines: Vec<String> = textures.iter().map(format_texture_line).collect();
    let worst = textures
        .iter()
        .min_by(|left, right| left.rgb_psnr.total_cmp(&right.rgb_psnr));
    if let Some(texture) = worst {
        lines.push(format!(
            "  worst psnr {:.1} dB (texture {}, target {COLOR_PSNR_TARGET} dB for colour)",
            texture.rgb_psnr, texture.index
        ));
    }
    lines
}
