use crate::bundle::model::{BundleCompression, BundleEntry, BundleError, EncodedStream};
use crate::bundle::util::{BUNDLE_MAGIC, BUNDLE_VERSION, HEADER_BYTES, STREAM_RECORD_BYTES};

const ENTRY_HEADER_BYTES: usize = 12;
const COMPRESSION_RAW: u8 = 0;
const COMPRESSION_ZSTD: u8 = 1;

fn build_limit_error(field: &'static str) -> BundleError {
    BundleError::LimitExceeded { field }
}

fn encode_compression(compression: BundleCompression) -> u8 {
    match compression {
        BundleCompression::Raw => COMPRESSION_RAW,
        BundleCompression::Zstd => COMPRESSION_ZSTD,
    }
}

fn compute_entries_byte_len(entries: &[BundleEntry]) -> Result<usize, BundleError> {
    let mut total = 0usize;
    for entry in entries {
        let path_len = entry.path.len();
        if u16::try_from(path_len).is_err() {
            return Err(BundleError::LimitExceeded { field: "path_len" });
        }
        total = total
            .checked_add(ENTRY_HEADER_BYTES)
            .and_then(|value| value.checked_add(path_len))
            .ok_or(BundleError::LimitExceeded {
                field: "entry_table",
            })?;
    }
    Ok(total)
}

fn push_stream_table(
    out: &mut Vec<u8>,
    streams: &[EncodedStream],
    mut data_offset: u64,
) -> Result<(), BundleError> {
    for stream in streams {
        let len = stream.payload.len();
        let compressed_len = u32::try_from(len).map_err(|_| build_limit_error("compressed_len"))?;
        out.push(encode_compression(stream.compression));
        out.extend_from_slice(&[0u8; 3]);
        out.extend_from_slice(&data_offset.to_le_bytes());
        out.extend_from_slice(&compressed_len.to_le_bytes());
        out.extend_from_slice(&stream.uncompressed_len.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        data_offset = data_offset.checked_add(u64::from(compressed_len)).ok_or(
            BundleError::LimitExceeded {
                field: "data_offset",
            },
        )?;
    }
    Ok(())
}

fn push_entry_table(out: &mut Vec<u8>, entries: &[BundleEntry]) -> Result<(), BundleError> {
    for entry in entries {
        let path_len = u16::try_from(entry.path.len())
            .map_err(|_| BundleError::LimitExceeded { field: "path_len" })?;
        out.extend_from_slice(&path_len.to_le_bytes());
        out.extend_from_slice(&entry.stream_index.to_le_bytes());
        out.extend_from_slice(&entry.offset.to_le_bytes());
        out.extend_from_slice(&entry.length.to_le_bytes());
        out.extend_from_slice(entry.path.as_bytes());
    }
    Ok(())
}

pub fn encode_bundle(
    streams: &[EncodedStream],
    entries: &[BundleEntry],
) -> Result<Vec<u8>, BundleError> {
    let stream_count = u32::try_from(streams.len()).map_err(|_| BundleError::LimitExceeded {
        field: "stream_count",
    })?;
    let entry_count = u32::try_from(entries.len()).map_err(|_| BundleError::LimitExceeded {
        field: "entry_count",
    })?;
    let streams_bytes = streams
        .len()
        .checked_mul(STREAM_RECORD_BYTES)
        .ok_or_else(|| build_limit_error("stream_table"))?;
    let entries_bytes = compute_entries_byte_len(entries)?;
    let payload_offset = HEADER_BYTES
        .checked_add(streams_bytes)
        .and_then(|value| value.checked_add(entries_bytes))
        .ok_or(BundleError::LimitExceeded {
            field: "header_size",
        })?;
    let payload_bytes: usize = streams.iter().map(|stream| stream.payload.len()).sum();
    let total_bytes = payload_offset.saturating_add(payload_bytes);
    let mut out = Vec::with_capacity(total_bytes);
    out.extend_from_slice(&BUNDLE_MAGIC);
    out.extend_from_slice(&BUNDLE_VERSION.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&stream_count.to_le_bytes());
    out.extend_from_slice(&entry_count.to_le_bytes());
    push_stream_table(&mut out, streams, payload_offset as u64)?;
    push_entry_table(&mut out, entries)?;
    for stream in streams {
        out.extend_from_slice(&stream.payload);
    }
    Ok(out)
}
