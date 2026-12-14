use crate::bundle::model::{
    BundleCompression, BundleEntry, BundleError, BundleIndex, BundleStream,
};
use ruzstd::decoding::StreamingDecoder;
use std::io::Read as _;

pub const BUNDLE_MAGIC: [u8; 4] = *b"SKB1";
pub const BUNDLE_VERSION: u16 = 1;
pub const HEADER_BYTES: usize = 16;
pub const STREAM_RECORD_BYTES: usize = 24;
const ENTRY_HEADER_BYTES: usize = 12;
pub const MAX_STREAM_BYTES: usize = 128 * 1024 * 1024;
const COMPRESSION_RAW: u8 = 0;
const COMPRESSION_ZSTD: u8 = 1;

fn take_slice<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    len: usize,
) -> Result<&'a [u8], BundleError> {
    let start = *cursor;
    let end = start
        .checked_add(len)
        .ok_or(BundleError::Truncated { offset: start })?;
    let slice = bytes
        .get(start..end)
        .ok_or(BundleError::Truncated { offset: start })?;
    *cursor = end;
    Ok(slice)
}

fn read_u16_le(bytes: &[u8], cursor: &mut usize) -> Result<u16, BundleError> {
    let slice = take_slice(bytes, cursor, 2)?;
    let array: [u8; 2] = slice
        .try_into()
        .map_err(|_| BundleError::Truncated { offset: *cursor })?;
    Ok(u16::from_le_bytes(array))
}

fn read_u32_le(bytes: &[u8], cursor: &mut usize) -> Result<u32, BundleError> {
    let slice = take_slice(bytes, cursor, 4)?;
    let array: [u8; 4] = slice
        .try_into()
        .map_err(|_| BundleError::Truncated { offset: *cursor })?;
    Ok(u32::from_le_bytes(array))
}

fn read_u64_le(bytes: &[u8], cursor: &mut usize) -> Result<u64, BundleError> {
    let slice = take_slice(bytes, cursor, 8)?;
    let array: [u8; 8] = slice
        .try_into()
        .map_err(|_| BundleError::Truncated { offset: *cursor })?;
    Ok(u64::from_le_bytes(array))
}

fn decode_compression(code: u8) -> Result<BundleCompression, BundleError> {
    match code {
        COMPRESSION_RAW => Ok(BundleCompression::Raw),
        COMPRESSION_ZSTD => Ok(BundleCompression::Zstd),
        other => Err(BundleError::UnknownCompression { code: other }),
    }
}

fn read_stream_record(
    bytes: &[u8],
    cursor: &mut usize,
    total_len: u64,
) -> Result<BundleStream, BundleError> {
    let head = take_slice(bytes, cursor, 4)?;
    let compression = decode_compression(head[0])?;
    let data_offset = read_u64_le(bytes, cursor)?;
    let compressed_len = read_u32_le(bytes, cursor)?;
    let uncompressed_len = read_u32_le(bytes, cursor)?;
    let _reserved = read_u32_le(bytes, cursor)?;
    let length = u64::from(compressed_len);
    let end = data_offset
        .checked_add(length)
        .ok_or(BundleError::OutOfBounds {
            offset: data_offset,
            length,
            limit: total_len,
        })?;
    if end > total_len {
        return Err(BundleError::OutOfBounds {
            offset: data_offset,
            length,
            limit: total_len,
        });
    }
    Ok(BundleStream {
        compression,
        data_offset,
        compressed_len,
        uncompressed_len,
    })
}

fn read_entry_record(
    bytes: &[u8],
    cursor: &mut usize,
    streams: &[BundleStream],
) -> Result<BundleEntry, BundleError> {
    let _ = bytes
        .get(*cursor..cursor.saturating_add(ENTRY_HEADER_BYTES))
        .ok_or(BundleError::Truncated { offset: *cursor })?;
    let path_len = usize::from(read_u16_le(bytes, cursor)?);
    let stream_index = read_u16_le(bytes, cursor)?;
    let offset = read_u32_le(bytes, cursor)?;
    let length = read_u32_le(bytes, cursor)?;
    let path_bytes = take_slice(bytes, cursor, path_len)?;
    let path = std::str::from_utf8(path_bytes)
        .map(str::to_owned)
        .map_err(|source| BundleError::InvalidUtf8 {
            source: Box::new(source),
        })?;
    let slot = usize::from(stream_index);
    let stream = streams
        .get(slot)
        .ok_or_else(|| BundleError::InvalidStreamIndex {
            path: path.clone(),
            stream_index,
        })?;
    let end = u64::from(offset).saturating_add(u64::from(length));
    let limit = u64::from(stream.uncompressed_len);
    if end > limit {
        return Err(BundleError::OutOfBounds {
            offset: u64::from(offset),
            length: u64::from(length),
            limit,
        });
    }
    Ok(BundleEntry {
        path,
        stream_index,
        offset,
        length,
    })
}

pub fn parse_bundle_index(bytes: &[u8]) -> Result<BundleIndex, BundleError> {
    let mut cursor = 0usize;
    let magic = take_slice(bytes, &mut cursor, 4)?;
    if magic != BUNDLE_MAGIC {
        return Err(BundleError::InvalidMagic);
    }
    let version = read_u16_le(bytes, &mut cursor)?;
    if version != BUNDLE_VERSION {
        return Err(BundleError::UnsupportedVersion { version });
    }
    let _flags = read_u16_le(bytes, &mut cursor)?;
    let stream_count = read_u32_le(bytes, &mut cursor)? as usize;
    let entry_count = read_u32_le(bytes, &mut cursor)? as usize;
    let total_len = bytes.len() as u64;
    let streams_min = stream_count
        .checked_mul(STREAM_RECORD_BYTES)
        .ok_or(BundleError::Truncated { offset: cursor })?;
    let remaining = bytes.len().saturating_sub(cursor);
    if streams_min > remaining {
        return Err(BundleError::Truncated { offset: cursor });
    }
    let mut streams = Vec::with_capacity(stream_count);
    for _ in 0..stream_count {
        streams.push(read_stream_record(bytes, &mut cursor, total_len)?);
    }
    let entries_min = entry_count
        .checked_mul(ENTRY_HEADER_BYTES)
        .ok_or(BundleError::Truncated { offset: cursor })?;
    let entries_remaining = bytes.len().saturating_sub(cursor);
    if entries_min > entries_remaining {
        return Err(BundleError::Truncated { offset: cursor });
    }
    let mut entries = Vec::with_capacity(entry_count);
    for _ in 0..entry_count {
        entries.push(read_entry_record(bytes, &mut cursor, &streams)?);
    }
    Ok(BundleIndex { streams, entries })
}

pub fn decompress_zstd(compressed: &[u8], expected_len: usize) -> Result<Vec<u8>, BundleError> {
    if expected_len > MAX_STREAM_BYTES {
        return Err(BundleError::OutOfBounds {
            offset: 0,
            length: expected_len as u64,
            limit: MAX_STREAM_BYTES as u64,
        });
    }
    let decoder = StreamingDecoder::new(compressed).map_err(|error| BundleError::Decompress {
        reason: error.to_string(),
    })?;
    let max_read = (expected_len as u64).saturating_add(1);
    let mut output = Vec::with_capacity(expected_len);
    decoder
        .take(max_read)
        .read_to_end(&mut output)
        .map_err(|error| BundleError::Decompress {
            reason: error.to_string(),
        })?;
    if output.len() != expected_len {
        return Err(BundleError::SizeMismatch {
            expected: expected_len,
            actual: output.len(),
        });
    }
    Ok(output)
}

pub fn read_bundle_stream(bundle: &[u8], stream: &BundleStream) -> Result<Vec<u8>, BundleError> {
    let start = usize::try_from(stream.data_offset).map_err(|_| BundleError::OutOfBounds {
        offset: stream.data_offset,
        length: u64::from(stream.compressed_len),
        limit: bundle.len() as u64,
    })?;
    let len = stream.compressed_len as usize;
    let end = start.checked_add(len).ok_or(BundleError::OutOfBounds {
        offset: stream.data_offset,
        length: u64::from(stream.compressed_len),
        limit: bundle.len() as u64,
    })?;
    let payload = bundle.get(start..end).ok_or(BundleError::OutOfBounds {
        offset: stream.data_offset,
        length: u64::from(stream.compressed_len),
        limit: bundle.len() as u64,
    })?;
    match stream.compression {
        BundleCompression::Raw => {
            let expected = stream.uncompressed_len as usize;
            if payload.len() != expected {
                return Err(BundleError::SizeMismatch {
                    expected,
                    actual: payload.len(),
                });
            }
            Ok(payload.to_vec())
        }
        BundleCompression::Zstd => decompress_zstd(payload, stream.uncompressed_len as usize),
    }
}
