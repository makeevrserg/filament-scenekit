use crate::pixel::model::Rgba8;
use crate::pixel::util::BYTES_PER_PIXEL;

const IDENTIFIER: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];
const VK_FORMAT_R8G8B8A8_UNORM: u32 = 37;
const HEADER_BYTES: u32 = 80;
const LEVEL_INDEX_BYTES: u32 = 24;
const SAMPLE_COUNT: u32 = 4;
const DFD_BLOCK_BYTES: u32 = 24 + 16 * SAMPLE_COUNT;
const DFD_BYTES: u32 = 4 + DFD_BLOCK_BYTES;
const DFD_VERSION: u32 = 2;
const COLOR_MODEL_RGBSDA: u32 = 1;
const PRIMARIES_BT709: u32 = 1;
const TRANSFER_LINEAR: u32 = 1;
const CHANNEL_ALPHA: u32 = 15;
const CHANNEL_MAX: u32 = 255;

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn encode_rgba8(image: &Rgba8) -> Vec<u8> {
    let level_offset = HEADER_BYTES + LEVEL_INDEX_BYTES + DFD_BYTES;
    let mut out = Vec::with_capacity(level_offset as usize + image.pixels.len());
    out.extend_from_slice(&IDENTIFIER);
    for value in [
        VK_FORMAT_R8G8B8A8_UNORM,
        1,
        image.width,
        image.height,
        0,
        0,
        1,
        1,
        0,
    ] {
        push_u32(&mut out, value);
    }
    for value in [HEADER_BYTES + LEVEL_INDEX_BYTES, DFD_BYTES, 0, 0] {
        push_u32(&mut out, value);
    }
    let pixel_bytes = image.pixels.len() as u64;
    for value in [0u64, 0, u64::from(level_offset), pixel_bytes, pixel_bytes] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    push_u32(&mut out, DFD_BYTES);
    push_u32(&mut out, 0);
    push_u32(&mut out, DFD_VERSION | (DFD_BLOCK_BYTES << 16));
    push_u32(
        &mut out,
        COLOR_MODEL_RGBSDA | (PRIMARIES_BT709 << 8) | (TRANSFER_LINEAR << 16),
    );
    push_u32(&mut out, 0);
    push_u32(&mut out, BYTES_PER_PIXEL as u32);
    push_u32(&mut out, 0);
    for (sample, channel) in [0, 1, 2, CHANNEL_ALPHA].into_iter().enumerate() {
        push_u32(&mut out, (sample as u32 * 8) | (7 << 16) | (channel << 24));
        push_u32(&mut out, 0);
        push_u32(&mut out, 0);
        push_u32(&mut out, CHANNEL_MAX);
    }
    out.extend_from_slice(&image.pixels);
    out
}
