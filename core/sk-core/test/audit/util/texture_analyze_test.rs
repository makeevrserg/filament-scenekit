use crate::audit::model::{GradientAxis, TextureFinding};
use crate::audit::util::analyze_rgba8_texture;

fn build_solid_rgba(width: u32, height: u32, pixel: [u8; 4]) -> Vec<u8> {
    let count = (width as usize) * (height as usize);
    let mut bytes = Vec::with_capacity(count * 4);
    for _ in 0..count {
        bytes.extend_from_slice(&pixel);
    }
    bytes
}

#[test]
fn given_solid_color_texture_when_analyzed_then_reports_only_solid_color() {
    let bytes = build_solid_rgba(64, 64, [120, 40, 200, 255]);
    let findings = analyze_rgba8_texture(64, 64, &bytes, true);
    assert_eq!(
        findings,
        vec![TextureFinding::SolidColor {
            width: 64,
            height: 64,
        }]
    );
}

#[test]
fn given_vertical_1d_gradient_when_analyzed_then_suggests_vertical_lut() {
    let (width, height) = (500u32, 500u32);
    let mut bytes = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        let value = ((y * 255) / (height - 1)) as u8;
        for _ in 0..width {
            bytes.extend_from_slice(&[value, 255 - value, 128, 255]);
        }
    }
    let findings = analyze_rgba8_texture(width, height, &bytes, true);
    assert_eq!(
        findings,
        vec![TextureFinding::Gradient1D {
            width: 500,
            height: 500,
            axis: GradientAxis::Vertical,
            suggested_width: 4,
            suggested_height: 256,
            savings_factor: 244,
        }]
    );
}

#[test]
fn given_horizontal_1d_gradient_when_analyzed_then_suggests_horizontal_lut() {
    let (width, height) = (500u32, 500u32);
    let mut bytes = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..height {
        for x in 0..width {
            let value = ((x * 255) / (width - 1)) as u8;
            bytes.extend_from_slice(&[value, value, 64, 255]);
        }
    }
    let findings = analyze_rgba8_texture(width, height, &bytes, false);
    assert_eq!(
        findings,
        vec![TextureFinding::Gradient1D {
            width: 500,
            height: 500,
            axis: GradientAxis::Horizontal,
            suggested_width: 256,
            suggested_height: 4,
            savings_factor: 244,
        }]
    );
}

#[test]
fn given_flat_palette_1024_texture_when_analyzed_then_respects_source_alpha_flag() {
    let (width, height) = (1024u32, 1024u32);
    let mut bytes = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        let band_y = (y / 128) as u8;
        for x in 0..width {
            let band_x = (x / 256) as u8;
            bytes.extend_from_slice(&[band_x * 60, band_y * 30, 100, 255]);
        }
    }

    let with_alpha = analyze_rgba8_texture(width, height, &bytes, true);
    assert_eq!(
        with_alpha,
        vec![
            TextureFinding::OpaqueAlpha {
                width: 1024,
                height: 1024,
            },
            TextureFinding::LowDetailOversized {
                width: 1024,
                height: 1024,
                unique_colors: 32,
                suggested_width: 512,
                suggested_height: 512,
            },
        ]
    );

    let without_alpha = analyze_rgba8_texture(width, height, &bytes, false);
    assert_eq!(
        without_alpha,
        vec![TextureFinding::LowDetailOversized {
            width: 1024,
            height: 1024,
            unique_colors: 32,
            suggested_width: 512,
            suggested_height: 512,
        }]
    );
}

#[test]
fn given_high_detail_texture_with_translucent_alpha_when_analyzed_then_returns_no_findings() {
    let (width, height) = (1024u32, 1024u32);
    let mut bytes = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let r = ((x.wrapping_mul(37) ^ y.wrapping_mul(17)) & 0xFF) as u8;
            let g = ((x.wrapping_mul(13) + y.wrapping_mul(29)) & 0xFF) as u8;
            let b = ((x ^ y) & 0xFF) as u8;
            let a = if (x + y).is_multiple_of(3) { 200 } else { 255 };
            bytes.extend_from_slice(&[r, g, b, a]);
        }
    }
    let findings = analyze_rgba8_texture(width, height, &bytes, true);
    assert!(findings.is_empty());
}
