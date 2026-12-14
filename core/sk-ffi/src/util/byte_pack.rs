use crate::model::ByteRange;

fn push_le_bytes(out: &mut Vec<u8>, values: impl ExactSizeIterator<Item = [u8; 4]>) -> ByteRange {
    let start = out.len();
    out.reserve(values.len() * 4);
    for bytes in values {
        out.extend_from_slice(&bytes);
    }
    ByteRange {
        offset: start as u32,
        length: (out.len() - start) as u32,
    }
}

pub(crate) fn push_le_f32s(out: &mut Vec<u8>, values: &[f32]) -> ByteRange {
    push_le_bytes(out, values.iter().copied().map(f32::to_le_bytes))
}

pub(crate) fn push_le_u32s(out: &mut Vec<u8>, values: &[u32]) -> ByteRange {
    push_le_bytes(out, values.iter().copied().map(u32::to_le_bytes))
}

pub(crate) fn push_le_i16s(out: &mut Vec<u8>, values: &[i16]) -> ByteRange {
    let start = out.len();
    out.reserve(values.len() * 2);
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
    ByteRange {
        offset: start as u32,
        length: (out.len() - start) as u32,
    }
}

pub(crate) fn encode_floats(values: impl IntoIterator<Item = f32>) -> Vec<u8> {
    values.into_iter().flat_map(f32::to_le_bytes).collect()
}

pub(crate) fn decode_floats(bytes: &[u8]) -> Vec<f32> {
    let (chunks, _) = bytes.as_chunks::<4>();
    chunks.iter().copied().map(f32::from_le_bytes).collect()
}

pub(crate) fn decode_u32s(bytes: &[u8]) -> Vec<u32> {
    let (chunks, _) = bytes.as_chunks::<4>();
    chunks.iter().copied().map(u32::from_le_bytes).collect()
}
