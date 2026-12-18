use godot::builtin::GString;
use godot::classes::Crypto;
use godot::obj::NewGd;

const RANDOM_BYTE_COUNT: i32 = 16;

fn slice_text(text: &str, from: usize, length: usize) -> String {
    text.chars().skip(from).take(length).collect()
}

pub fn build_random_uuid() -> String {
    let mut bytes = Crypto::new_gd().generate_random_bytes(RANDOM_BYTE_COUNT);
    let slice = bytes.as_mut_slice();
    if let Some(version) = slice.get_mut(6) {
        *version = (*version & 0x0f) | 0x40;
    }
    if let Some(variant) = slice.get_mut(8) {
        *variant = (*variant & 0x3f) | 0x80;
    }
    let hex = bytes.hex_encode().to_string();
    format!(
        "{}-{}-{}-{}-{}",
        slice_text(&hex, 0, 8),
        slice_text(&hex, 8, 4),
        slice_text(&hex, 12, 4),
        slice_text(&hex, 16, 4),
        slice_text(&hex, 20, 12)
    )
}

pub fn build_name_uuid(text: &str) -> String {
    let hex = GString::from(text).md5_text().to_string();
    format!(
        "{}-{}-4{}-8{}-{}",
        slice_text(&hex, 0, 8),
        slice_text(&hex, 8, 4),
        slice_text(&hex, 13, 3),
        slice_text(&hex, 17, 3),
        slice_text(&hex, 20, 12)
    )
}
