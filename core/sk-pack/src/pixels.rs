use std::io::Cursor;

use jpeg_decoder::PixelFormat;
use png::{BitDepth, ColorType, Transformations};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const JPEG_SIGNATURE: [u8; 3] = [0xFF, 0xD8, 0xFF];
pub(crate) const BYTES_PER_PIXEL: usize = 4;

pub(crate) struct Rgba8 {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Rgba8 {
    pub(crate) fn has_alpha(&self) -> bool {
        self.pixels.chunks_exact(BYTES_PER_PIXEL).any(|pixel| pixel[3] != u8::MAX)
    }
}

pub(crate) fn decode(bytes: &[u8]) -> Result<Rgba8, String> {
    if bytes.starts_with(&PNG_SIGNATURE) {
        decode_png(bytes)
    } else if bytes.starts_with(&JPEG_SIGNATURE) {
        decode_jpeg(bytes)
    } else {
        Err("only PNG and JPEG images are baked".to_string())
    }
}

pub(crate) fn encode_png(image: &Rgba8) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width, image.height);
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|error| error.to_string())?;
    writer.write_image_data(&image.pixels).map_err(|error| error.to_string())?;
    writer.finish().map_err(|error| error.to_string())?;
    Ok(out)
}

pub(crate) fn decode_png(bytes: &[u8]) -> Result<Rgba8, String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::EXPAND);
    let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
    let mut buffer = vec![0; reader.output_buffer_size().ok_or("image too large")?];
    let frame = reader.next_frame(&mut buffer).map_err(|error| error.to_string())?;
    if frame.bit_depth != BitDepth::Eight {
        return Err(format!("{:?} bits per channel; only 8-bit images are baked", frame.bit_depth));
    }
    let data = &buffer[..frame.buffer_size()];
    let pixels = match frame.color_type {
        ColorType::Rgba => data.to_vec(),
        ColorType::Rgb => data.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], u8::MAX]).collect(),
        ColorType::GrayscaleAlpha => data.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        ColorType::Grayscale => data.iter().flat_map(|&v| [v, v, v, u8::MAX]).collect(),
        ColorType::Indexed => return Err("palette left unexpanded".to_string()),
    };
    sized(frame.width, frame.height, pixels)
}

fn decode_jpeg(bytes: &[u8]) -> Result<Rgba8, String> {
    let mut decoder = jpeg_decoder::Decoder::new(Cursor::new(bytes));
    let data = decoder.decode().map_err(|error| error.to_string())?;
    let info = decoder.info().ok_or("JPEG has no header")?;
    let pixels = match info.pixel_format {
        PixelFormat::RGB24 => data.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], u8::MAX]).collect(),
        PixelFormat::L8 => data.iter().flat_map(|&v| [v, v, v, u8::MAX]).collect(),
        other => return Err(format!("{other:?} JPEG is not supported; only RGB and grayscale are baked")),
    };
    sized(u32::from(info.width), u32::from(info.height), pixels)
}

fn sized(width: u32, height: u32, pixels: Vec<u8>) -> Result<Rgba8, String> {
    if pixels.len() != width as usize * height as usize * BYTES_PER_PIXEL {
        return Err("decoded size does not match the image size".to_string());
    }
    Ok(Rgba8 { width, height, pixels })
}
