use crate::astc::model::AstcBlockSize;

const VK_FORMAT_ASTC_4X4_UNORM: u32 = 157;
const VK_FORMAT_ASTC_4X4_SRGB: u32 = 158;
const VK_FORMAT_ASTC_6X6_UNORM: u32 = 165;
const VK_FORMAT_ASTC_6X6_SRGB: u32 = 166;
const VK_FORMAT_ASTC_8X8_UNORM: u32 = 171;
const VK_FORMAT_ASTC_8X8_SRGB: u32 = 172;

impl AstcBlockSize {
    pub fn edge(self) -> u32 {
        match self {
            Self::B4x4 => 4,
            Self::B6x6 => 6,
            Self::B8x8 => 8,
        }
    }

    pub fn vk_format(self, is_srgb: bool) -> u32 {
        match (self, is_srgb) {
            (Self::B4x4, false) => VK_FORMAT_ASTC_4X4_UNORM,
            (Self::B4x4, true) => VK_FORMAT_ASTC_4X4_SRGB,
            (Self::B6x6, false) => VK_FORMAT_ASTC_6X6_UNORM,
            (Self::B6x6, true) => VK_FORMAT_ASTC_6X6_SRGB,
            (Self::B8x8, false) => VK_FORMAT_ASTC_8X8_UNORM,
            (Self::B8x8, true) => VK_FORMAT_ASTC_8X8_SRGB,
        }
    }

    pub fn cli_flag(self) -> &'static str {
        match self {
            Self::B4x4 => "-ldr_4x4",
            Self::B6x6 => "-ldr_6x6",
            Self::B8x8 => "-ldr_8x8",
        }
    }

    pub fn unpack_format_code(self) -> &'static str {
        match self {
            Self::B4x4 => "10",
            Self::B6x6 => "31",
            Self::B8x8 => "36",
        }
    }

    pub fn decoded_level_0_file(self) -> &'static str {
        match self {
            Self::B4x4 => "astc_unpacked_rgba_ASTC_LDR_4X4_RGBA_level_0_face_0_layer_0000.png",
            Self::B6x6 => "astc_unpacked_rgba_ASTC_LDR_6X6_RGBA_level_0_face_0_layer_0000.png",
            Self::B8x8 => "astc_unpacked_rgba_ASTC_LDR_8X8_RGBA_level_0_face_0_layer_0000.png",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::B4x4 => "4x4",
            Self::B6x6 => "6x6",
            Self::B8x8 => "8x8",
        }
    }
}
