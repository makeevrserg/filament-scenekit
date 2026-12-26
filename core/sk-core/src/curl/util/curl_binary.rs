use crate::curl::model::{CurlBinaryError, CurlPaths, DecodedCurlPaths};
use crate::math::model::Vec3;

const CURL_BINARY_MAGIC: [u8; 4] = *b"SKC1";
const CURL_BINARY_VERSION: u32 = 1;
const POINT_BYTES: usize = 3 * size_of::<f32>();

fn take_slice<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    len: usize,
) -> Result<&'a [u8], CurlBinaryError> {
    let start = *cursor;
    let end = start
        .checked_add(len)
        .ok_or(CurlBinaryError::Truncated { offset: start })?;
    let slice = bytes
        .get(start..end)
        .ok_or(CurlBinaryError::Truncated { offset: start })?;
    *cursor = end;
    Ok(slice)
}

fn read_u32_le(bytes: &[u8], cursor: &mut usize) -> Result<u32, CurlBinaryError> {
    let slice = take_slice(bytes, cursor, size_of::<u32>())?;
    let array: [u8; 4] = slice
        .try_into()
        .map_err(|_| CurlBinaryError::Truncated { offset: *cursor })?;
    Ok(u32::from_le_bytes(array))
}

fn read_i32_le(bytes: &[u8], cursor: &mut usize) -> Result<i32, CurlBinaryError> {
    let slice = take_slice(bytes, cursor, size_of::<i32>())?;
    let array: [u8; 4] = slice
        .try_into()
        .map_err(|_| CurlBinaryError::Truncated { offset: *cursor })?;
    Ok(i32::from_le_bytes(array))
}

fn read_u32_vec(bytes: &[u8], cursor: &mut usize) -> Result<Vec<u32>, CurlBinaryError> {
    let count = read_u32_le(bytes, cursor)? as usize;
    let byte_len = count
        .checked_mul(size_of::<u32>())
        .ok_or(CurlBinaryError::Truncated { offset: *cursor })?;
    let slice = take_slice(bytes, cursor, byte_len)?;
    let (chunks, _) = slice.as_chunks::<4>();
    Ok(chunks.iter().copied().map(u32::from_le_bytes).collect())
}

fn decode_slot(raw: i32) -> Result<Option<usize>, CurlBinaryError> {
    if raw == -1 {
        return Ok(None);
    }
    let slot = usize::try_from(raw).map_err(|_| CurlBinaryError::InvalidSlot { slot: raw })?;
    Ok(Some(slot))
}

fn validate_lengths(lengths: &[u32], cursor: usize) -> Result<usize, CurlBinaryError> {
    let mut total_points = 0usize;
    for (index, &length) in lengths.iter().enumerate() {
        if length == 0 {
            return Err(CurlBinaryError::ZeroLengthPath { index });
        }
        total_points = total_points
            .checked_add(length as usize)
            .ok_or(CurlBinaryError::Truncated { offset: cursor })?;
    }
    Ok(total_points)
}

fn decode_ended_flags(
    ended_indices: &[u32],
    path_count: usize,
) -> Result<Vec<bool>, CurlBinaryError> {
    let mut ended = vec![false; path_count];
    for &index in ended_indices {
        let slot = ended
            .get_mut(index as usize)
            .ok_or(CurlBinaryError::EndedOutOfBounds { index, path_count })?;
        *slot = true;
    }
    Ok(ended)
}

fn decode_points_by_length(point_bytes: &[u8], lengths: &[u32]) -> Vec<Vec<Vec3>> {
    let (point_chunks, _) = point_bytes.as_chunks::<POINT_BYTES>();
    let mut points = point_chunks.iter().map(|chunk| {
        let (coords, _) = chunk.as_chunks::<4>();
        [
            f32::from_le_bytes(coords[0]),
            f32::from_le_bytes(coords[1]),
            f32::from_le_bytes(coords[2]),
        ]
    });
    lengths
        .iter()
        .map(|&length| points.by_ref().take(length as usize).collect())
        .collect()
}

fn write_u32_slice(out: &mut Vec<u8>, values: &[u32]) {
    for &value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
}

pub(crate) fn encode_curl_binary(
    node: &str,
    slot: Option<usize>,
    built: &CurlPaths,
) -> Option<Vec<u8>> {
    let scale = *built.scales.first()?;
    let is_uniform = built
        .scales
        .iter()
        .all(|value| value.to_bits() == scale.to_bits());
    let is_traced = built.paths.iter().any(|path| path.len() > 1);
    if !is_uniform || !is_traced || built.paths.iter().any(Vec::is_empty) {
        return None;
    }
    let node_bytes = node.as_bytes();
    let node_len = u32::try_from(node_bytes.len()).ok()?;
    let slot_value = match slot {
        Some(value) => i32::try_from(value).ok()?,
        None => -1,
    };
    let lengths: Vec<u32> = built
        .paths
        .iter()
        .map(|path| u32::try_from(path.len()).ok())
        .collect::<Option<_>>()?;
    let total_points: usize = lengths
        .iter()
        .try_fold(0usize, |sum, &len| sum.checked_add(len as usize))?;
    let ended: Vec<u32> = built
        .ended
        .iter()
        .enumerate()
        .filter(|(_, is_ended)| **is_ended)
        .map(|(index, _)| index as u32)
        .collect();
    let path_count = u32::try_from(lengths.len()).ok()?;
    let ended_count = u32::try_from(ended.len()).ok()?;
    let capacity = 40
        + node_bytes.len()
        + (lengths.len() + ended.len()) * size_of::<u32>()
        + total_points.checked_mul(POINT_BYTES)?;
    let mut out = Vec::with_capacity(capacity);
    out.extend_from_slice(&CURL_BINARY_MAGIC);
    write_u32_slice(&mut out, &[CURL_BINARY_VERSION, node_len]);
    out.extend_from_slice(node_bytes);
    out.extend_from_slice(&slot_value.to_le_bytes());
    write_u32_slice(&mut out, &built.key);
    write_u32_slice(&mut out, &[scale.to_bits(), path_count]);
    write_u32_slice(&mut out, &lengths);
    out.extend_from_slice(&ended_count.to_le_bytes());
    write_u32_slice(&mut out, &ended);
    for point in built.paths.iter().flatten() {
        for coord in point {
            out.extend_from_slice(&coord.to_le_bytes());
        }
    }
    Some(out)
}

pub(crate) fn decode_curl_binary(bytes: &[u8]) -> Result<DecodedCurlPaths, CurlBinaryError> {
    let mut cursor = 0usize;
    let magic = take_slice(bytes, &mut cursor, 4)?;
    if magic != CURL_BINARY_MAGIC {
        return Err(CurlBinaryError::InvalidMagic);
    }
    let version = read_u32_le(bytes, &mut cursor)?;
    if version != CURL_BINARY_VERSION {
        return Err(CurlBinaryError::UnsupportedVersion { version });
    }
    let node_len = read_u32_le(bytes, &mut cursor)? as usize;
    let node_bytes = take_slice(bytes, &mut cursor, node_len)?;
    let node = std::str::from_utf8(node_bytes)
        .map(str::to_owned)
        .map_err(|_| CurlBinaryError::InvalidUtf8)?;
    let slot = decode_slot(read_i32_le(bytes, &mut cursor)?)?;
    let key = [
        read_u32_le(bytes, &mut cursor)?,
        read_u32_le(bytes, &mut cursor)?,
        read_u32_le(bytes, &mut cursor)?,
        read_u32_le(bytes, &mut cursor)?,
    ];
    let scale_bits = read_u32_le(bytes, &mut cursor)?;
    let lengths = read_u32_vec(bytes, &mut cursor)?;
    let total_points = validate_lengths(&lengths, cursor)?;
    let ended_indices = read_u32_vec(bytes, &mut cursor)?;
    let ended = decode_ended_flags(&ended_indices, lengths.len())?;
    let point_byte_len = total_points
        .checked_mul(POINT_BYTES)
        .ok_or(CurlBinaryError::Truncated { offset: cursor })?;
    let point_bytes = take_slice(bytes, &mut cursor, point_byte_len)?;
    let remaining = bytes.len().saturating_sub(cursor);
    if remaining != 0 {
        return Err(CurlBinaryError::TrailingBytes { remaining });
    }
    let paths = decode_points_by_length(point_bytes, &lengths);
    let scales = vec![f32::from_bits(scale_bits); lengths.len()];
    Ok(DecodedCurlPaths {
        node,
        slot,
        paths: CurlPaths {
            key,
            scales,
            paths,
            ended,
            motions: Vec::new(),
            cursor: 0,
        },
    })
}
