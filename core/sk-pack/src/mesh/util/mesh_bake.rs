use crate::mesh::model::{MeshError, Section, SliceReader};
use sk_core::manifest::model::Primitive;
use sk_core::math::util::compute_mesh_quats;

const MAGIC: u32 = u32::from_le_bytes(*b"SKM1");
const VERSION: u32 = 1;
const SECTION_COUNT: usize = 6;
const HEADER_BYTES: usize = 4 * 4 + 6 * 4 + SECTION_COUNT * 2 * 4;
const FLAG_ORIENT_WITH_UVS: u32 = 1;
const FLAG_HAS_QUATS: u32 = 2;
const BYTE_MAX: f32 = 255.0;

fn decode_floats(bytes: &[u8]) -> Vec<f32> {
    let (chunks, _) = bytes.as_chunks::<4>();
    chunks.iter().copied().map(f32::from_le_bytes).collect()
}

fn decode_indices(bytes: &[u8], is_u16: bool) -> Vec<u32> {
    if is_u16 {
        let (chunks, _) = bytes.as_chunks::<2>();
        return chunks
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .map(u32::from)
            .collect();
    }
    let (chunks, _) = bytes.as_chunks::<4>();
    chunks.iter().copied().map(u32::from_le_bytes).collect()
}

fn encode_floats(values: &[f32]) -> Vec<u8> {
    values.iter().copied().flat_map(f32::to_le_bytes).collect()
}

fn encode_quats(
    positions: &[f32],
    normals: Option<&[f32]>,
    uvs: Option<&[f32]>,
    tangents: Option<&[f32]>,
    indices: &[u32],
) -> Vec<u8> {
    compute_mesh_quats(positions, normals, uvs, tangents, indices)
        .into_iter()
        .flat_map(i16::to_le_bytes)
        .collect()
}

fn read_attribute(
    primitive: &Primitive,
    kind: &str,
    reader: &mut SliceReader,
) -> Result<Option<Vec<u8>>, MeshError> {
    let Some(attribute) = primitive
        .attributes
        .iter()
        .find(|attribute| attribute.semantic.kind == kind && attribute.semantic.set == 0)
    else {
        return Ok(None);
    };
    reader.read(&attribute.accessor)
}

fn build_colors(colors: Option<&[f32]>, count: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(count * 4);
    for vertex in 0..count {
        for channel in 0..4 {
            let value = match colors {
                Some(values) if values.len() >= (vertex + 1) * 4 => values[vertex * 4 + channel],
                _ => 1.0,
            };
            out.push((value.clamp(0.0, 1.0) * BYTE_MAX + 0.5) as i32 as u8);
        }
    }
    out
}

fn select_min_f32(left: f32, right: f32) -> f32 {
    if left.is_nan() {
        return left;
    }
    if left == 0.0 && right == 0.0 && right.is_sign_negative() {
        return right;
    }
    if left <= right { left } else { right }
}

fn select_max_f32(left: f32, right: f32) -> f32 {
    if left.is_nan() {
        return left;
    }
    if left == 0.0 && right == 0.0 && left.is_sign_negative() {
        return right;
    }
    if left >= right { left } else { right }
}

fn compute_bounds(positions: &[f32]) -> [f32; 6] {
    let mut bounds = [
        f32::MAX,
        f32::MAX,
        f32::MAX,
        -f32::MAX,
        -f32::MAX,
        -f32::MAX,
    ];
    for (index, &value) in positions.iter().enumerate() {
        let axis = index % 3;
        bounds[axis] = select_min_f32(bounds[axis], value);
        bounds[axis + 3] = select_max_f32(bounds[axis + 3], value);
    }
    bounds
}

fn encode_mesh(
    count: u32,
    flags: u32,
    bounds: [f32; 6],
    sections: &[Vec<u8>],
    trailing_quats: &[u8],
) -> Vec<u8> {
    let mut placed = Vec::with_capacity(SECTION_COUNT);
    let mut offset = HEADER_BYTES;
    for index in 0..SECTION_COUNT {
        let length = sections.get(index).map_or(0, Vec::len);
        let section_offset = if length == 0 { 0 } else { offset as u32 };
        placed.push(Section {
            offset: section_offset,
            length: length as u32,
        });
        offset += length;
    }
    let mut out = Vec::with_capacity(offset + trailing_quats.len());
    for value in [MAGIC, VERSION, count, flags] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    for value in bounds {
        out.extend_from_slice(&value.to_le_bytes());
    }
    for section in &placed {
        out.extend_from_slice(&section.offset.to_le_bytes());
        out.extend_from_slice(&section.length.to_le_bytes());
    }
    for section in sections {
        out.extend_from_slice(section);
    }
    out.extend_from_slice(trailing_quats);
    out
}

pub(crate) fn bake_mesh(
    primitive: &Primitive,
    reader: &mut SliceReader,
) -> Result<Option<Vec<u8>>, MeshError> {
    let Some(positions) = read_attribute(primitive, "position", reader)?
        .as_deref()
        .map(decode_floats)
    else {
        return Ok(None);
    };
    let normals = read_attribute(primitive, "normal", reader)?
        .as_deref()
        .map(decode_floats);
    let uvs = read_attribute(primitive, "texCoord", reader)?
        .as_deref()
        .map(decode_floats);
    let colors = read_attribute(primitive, "color", reader)?
        .as_deref()
        .map(decode_floats);
    let tangents = read_attribute(primitive, "tangent", reader)?
        .as_deref()
        .map(decode_floats);
    let indices = match primitive.indices.as_ref() {
        Some(accessor) => reader
            .read(accessor)?
            .map(|bytes| decode_indices(&bytes, accessor.component_type == "u16")),
        None => None,
    };
    let count = positions.len() / 3;
    let indices = indices.unwrap_or_else(|| (0..count as u32).collect());
    if count == 0 || indices.is_empty() {
        return Ok(Some(encode_mesh(0, 0, [0.0; 6], &[], &[])));
    }
    let has_uvs = uvs.as_ref().is_some_and(|values| values.len() >= count * 2);
    let orient_uvs = uvs.as_deref().filter(|_| has_uvs);
    let quats_bytes = encode_quats(
        &positions,
        normals.as_deref(),
        orient_uvs,
        tangents.as_deref(),
        &indices,
    );
    let uv_values = match uvs {
        Some(values) if has_uvs => values,
        _ => vec![0.0; count * 2],
    };
    let color_bytes = build_colors(colors.as_deref(), count);
    let sections: [Vec<u8>; SECTION_COUNT] = [
        encode_floats(&positions),
        normals.as_deref().map(encode_floats).unwrap_or_default(),
        encode_floats(&uv_values),
        tangents.as_deref().map(encode_floats).unwrap_or_default(),
        color_bytes,
        indices.iter().copied().flat_map(u32::to_le_bytes).collect(),
    ];
    let flags = (if has_uvs { FLAG_ORIENT_WITH_UVS } else { 0 }) | FLAG_HAS_QUATS;
    Ok(Some(encode_mesh(
        count as u32,
        flags,
        compute_bounds(&positions),
        &sections,
        &quats_bytes,
    )))
}
