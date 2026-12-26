use crate::astc::model::{AstcBlockSize, AstcError};
use crate::astc::util::verify_astc_layout;

const IDENTIFIER: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];
const HEADER_BYTES: usize = 80;
const LEVEL_INDEX_BYTES: usize = 24;
const BLOCK_BYTES: u64 = 16;

fn build_synthetic_ktx2(width: u32, height: u32, vk_format: u32, block_edge: u32) -> Vec<u8> {
    let levels = u32::BITS - width.max(height).leading_zeros();
    let mut level_lengths = Vec::with_capacity(levels as usize);
    let mut payload_bytes = 0u64;
    for level in 0..levels {
        let level_w = (width >> level).max(1);
        let level_h = (height >> level).max(1);
        let blocks =
            u64::from(level_w.div_ceil(block_edge)) * u64::from(level_h.div_ceil(block_edge));
        let len = blocks * BLOCK_BYTES;
        level_lengths.push(len);
        payload_bytes += len;
    }
    let data_start = (HEADER_BYTES + levels as usize * LEVEL_INDEX_BYTES) as u64;
    let total_len = data_start as usize + payload_bytes as usize;
    let mut bytes = vec![0u8; total_len];
    bytes[0..12].copy_from_slice(&IDENTIFIER);
    bytes[12..16].copy_from_slice(&vk_format.to_le_bytes());
    bytes[20..24].copy_from_slice(&width.to_le_bytes());
    bytes[24..28].copy_from_slice(&height.to_le_bytes());
    bytes[36..40].copy_from_slice(&1u32.to_le_bytes());
    bytes[40..44].copy_from_slice(&levels.to_le_bytes());

    let mut offset = data_start;
    for (level, length) in level_lengths.into_iter().enumerate() {
        let entry = HEADER_BYTES + level * LEVEL_INDEX_BYTES;
        bytes[entry..entry + 8].copy_from_slice(&offset.to_le_bytes());
        bytes[entry + 8..entry + 16].copy_from_slice(&length.to_le_bytes());
        bytes[entry + 16..entry + 24].copy_from_slice(&length.to_le_bytes());
        offset += length;
    }
    bytes
}

struct AstcFormatCase {
    block_size: AstcBlockSize,
    is_srgb: bool,
    vk_format: u32,
    edge: u32,
}

#[test]
fn given_valid_astc_ktx2_buffers_when_verified_then_accepts_4x4_6x6_and_8x8_in_srgb_and_linear() {
    let cases = [
        AstcFormatCase {
            block_size: AstcBlockSize::B4x4,
            is_srgb: false,
            vk_format: 157,
            edge: 4,
        },
        AstcFormatCase {
            block_size: AstcBlockSize::B4x4,
            is_srgb: true,
            vk_format: 158,
            edge: 4,
        },
        AstcFormatCase {
            block_size: AstcBlockSize::B6x6,
            is_srgb: false,
            vk_format: 165,
            edge: 6,
        },
        AstcFormatCase {
            block_size: AstcBlockSize::B6x6,
            is_srgb: true,
            vk_format: 166,
            edge: 6,
        },
        AstcFormatCase {
            block_size: AstcBlockSize::B8x8,
            is_srgb: false,
            vk_format: 171,
            edge: 8,
        },
        AstcFormatCase {
            block_size: AstcBlockSize::B8x8,
            is_srgb: true,
            vk_format: 172,
            edge: 8,
        },
    ];
    for case in cases {
        let bytes = build_synthetic_ktx2(50, 30, case.vk_format, case.edge);
        let result = verify_astc_layout(&bytes, 50, 30, case.is_srgb, case.block_size);
        assert!(result.is_ok());
    }
}

#[test]
fn given_mismatched_format_or_color_space_when_verified_then_returns_invalid_header() {
    let bytes_6x6_srgb = build_synthetic_ktx2(64, 32, 166, 6);

    assert!(matches!(
        verify_astc_layout(&bytes_6x6_srgb, 64, 32, true, AstcBlockSize::B4x4),
        Err(AstcError::InvalidHeader {
            block_size: "4x4",
            ..
        })
    ));
    assert!(matches!(
        verify_astc_layout(&bytes_6x6_srgb, 64, 32, false, AstcBlockSize::B6x6),
        Err(AstcError::InvalidHeader {
            block_size: "6x6",
            ..
        })
    ));
    assert!(matches!(
        verify_astc_layout(&bytes_6x6_srgb, 64, 32, true, AstcBlockSize::B8x8),
        Err(AstcError::InvalidHeader {
            block_size: "8x8",
            ..
        })
    ));
}

#[test]
fn given_wrong_level_size_or_truncation_when_verified_then_returns_layout_error() {
    let mismatched_levels = build_synthetic_ktx2(64, 64, 166, 4);
    assert!(matches!(
        verify_astc_layout(&mismatched_levels, 64, 64, true, AstcBlockSize::B6x6),
        Err(AstcError::InvalidLevel { level: 0 })
    ));

    let valid_8x8 = build_synthetic_ktx2(64, 64, 172, 8);
    let truncated = &valid_8x8[..valid_8x8.len() - 16];
    assert!(matches!(
        verify_astc_layout(truncated, 64, 64, true, AstcBlockSize::B8x8),
        Err(AstcError::InvalidLevel { .. })
    ));

    let not_ktx2 = vec![0u8; 128];
    assert!(matches!(
        verify_astc_layout(&not_ktx2, 64, 64, true, AstcBlockSize::B6x6),
        Err(AstcError::NotKtx2)
    ));
}
