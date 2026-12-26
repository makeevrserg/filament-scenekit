use crate::pixel::model::{PixelError, Rgba8};
use jpeg_decoder::PixelFormat;
use png::{BitDepth, ColorType, Transformations};
use std::io::Cursor;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const JPEG_SIGNATURE: [u8; 3] = [0xFF, 0xD8, 0xFF];
pub(crate) const BYTES_PER_PIXEL: usize = 4;

fn create_rgba8(
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    has_source_alpha: bool,
) -> Result<Rgba8, PixelError> {
    if pixels.len() != width as usize * height as usize * BYTES_PER_PIXEL {
        return Err(PixelError::SizeMismatch);
    }
    Ok(Rgba8 {
        width,
        height,
        pixels,
        has_source_alpha,
    })
}

fn decode_jpeg(bytes: &[u8]) -> Result<Rgba8, PixelError> {
    let mut decoder = jpeg_decoder::Decoder::new(Cursor::new(bytes));
    let data = decoder.decode().map_err(|error| PixelError::JpegDecode {
        source: Box::new(error),
    })?;
    let info = decoder.info().ok_or(PixelError::MissingJpegHeader)?;
    let pixels = match info.pixel_format {
        PixelFormat::RGB24 => {
            let (chunks, _) = data.as_chunks::<3>();
            chunks
                .iter()
                .flat_map(|pixel| [pixel[0], pixel[1], pixel[2], u8::MAX])
                .collect()
        }
        PixelFormat::L8 => data
            .iter()
            .flat_map(|&luma| [luma, luma, luma, u8::MAX])
            .collect(),
        other => {
            return Err(PixelError::UnsupportedJpegFormat {
                format: format!("{other:?}"),
            });
        }
    };
    create_rgba8(
        u32::from(info.width),
        u32::from(info.height),
        pixels,
        false,
    )
}

pub(crate) fn decode_png(bytes: &[u8]) -> Result<Rgba8, PixelError> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::EXPAND);
    let mut reader = decoder.read_info().map_err(|error| PixelError::PngCodec {
        source: Box::new(error),
    })?;
    let size = reader
        .output_buffer_size()
        .ok_or(PixelError::ImageTooLarge)?;
    let mut buffer = vec![0; size];
    let frame = reader
        .next_frame(&mut buffer)
        .map_err(|error| PixelError::PngCodec {
            source: Box::new(error),
        })?;
    if frame.bit_depth != BitDepth::Eight {
        return Err(PixelError::UnsupportedBitDepth {
            bit_depth: format!("{:?}", frame.bit_depth),
        });
    }
    let data = &buffer[..frame.buffer_size()];
    let pixels = match frame.color_type {
        ColorType::Rgba => data.to_vec(),
        ColorType::Rgb => {
            let (chunks, _) = data.as_chunks::<3>();
            chunks
                .iter()
                .flat_map(|pixel| [pixel[0], pixel[1], pixel[2], u8::MAX])
                .collect()
        }
        ColorType::GrayscaleAlpha => {
            let (chunks, _) = data.as_chunks::<2>();
            chunks
                .iter()
                .flat_map(|pixel| [pixel[0], pixel[0], pixel[0], pixel[1]])
                .collect()
        }
        ColorType::Grayscale => data
            .iter()
            .flat_map(|&luma| [luma, luma, luma, u8::MAX])
            .collect(),
        ColorType::Indexed => return Err(PixelError::UnexpandedPalette),
    };
    let has_source_alpha = matches!(
        frame.color_type,
        ColorType::Rgba | ColorType::GrayscaleAlpha
    );
    create_rgba8(frame.width, frame.height, pixels, has_source_alpha)
}

pub(crate) fn decode_image(bytes: &[u8]) -> Result<Rgba8, PixelError> {
    if bytes.starts_with(&PNG_SIGNATURE) {
        decode_png(bytes)
    } else if bytes.starts_with(&JPEG_SIGNATURE) {
        decode_jpeg(bytes)
    } else {
        Err(PixelError::UnsupportedFormat)
    }
}

pub(crate) fn encode_png(image: &Rgba8) -> Result<Vec<u8>, PixelError> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width, image.height);
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|error| PixelError::PngCodec {
            source: Box::new(error),
        })?;
    writer
        .write_image_data(&image.pixels)
        .map_err(|error| PixelError::PngCodec {
            source: Box::new(error),
        })?;
    writer.finish().map_err(|error| PixelError::PngCodec {
        source: Box::new(error),
    })?;
    Ok(out)
}
