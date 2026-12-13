use crate::image::model::ImageSize;
use std::fs;
use std::path::Path;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

fn is_sof_marker(marker: u8) -> bool {
    (0xc0..=0xcf).contains(&marker) && marker != 0xc4 && marker != 0xc8 && marker != 0xcc
}

fn find_png_size(bytes: &[u8]) -> Option<ImageSize> {
    if bytes.len() <= 24 || bytes[..8] != PNG_SIGNATURE {
        return None;
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Some(ImageSize { width, height })
}

fn find_jpeg_size(bytes: &[u8]) -> Option<ImageSize> {
    if bytes.len() <= 4 || bytes[0] != 0xff || bytes[1] != 0xd8 {
        return None;
    }
    let mut index = 2;
    while index + 9 < bytes.len() {
        if bytes[index] != 0xff {
            index += 1;
            continue;
        }
        let marker = bytes[index + 1];
        if marker == 0xff {
            index += 1;
            continue;
        }
        if is_sof_marker(marker) {
            let height = u32::from(u16::from_be_bytes([bytes[index + 5], bytes[index + 6]]));
            let width = u32::from(u16::from_be_bytes([bytes[index + 7], bytes[index + 8]]));
            return Some(ImageSize { width, height });
        }
        let length = usize::from(u16::from_be_bytes([bytes[index + 2], bytes[index + 3]]));
        index += 2 + length;
    }
    None
}

pub(crate) fn find_image_size(path: &Path) -> Option<ImageSize> {
    let bytes = fs::read(path).ok()?;
    find_png_size(&bytes).or_else(|| find_jpeg_size(&bytes))
}
