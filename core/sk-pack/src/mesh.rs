use std::collections::HashMap;
use std::path::{Path, PathBuf};

use sk_core::manifest::{Accessor, Primitive};

const MAGIC: u32 = u32::from_le_bytes(*b"SKM1");
const VERSION: u32 = 1;
const SECTION_COUNT: usize = 6;
const HEADER_BYTES: usize = 4 * 4 + 6 * 4 + SECTION_COUNT * 2 * 4;
const FLAG_ORIENT_WITH_UVS: u32 = 1;
const BYTE_MAX: f32 = 255.0;

pub(crate) struct SliceReader {
    root: PathBuf,
    files: HashMap<String, Vec<u8>>,
}

impl SliceReader {
    pub(crate) fn new(root: &Path) -> Self {
        Self { root: root.to_path_buf(), files: HashMap::new() }
    }

    fn read(&mut self, accessor: &Accessor) -> Result<Option<Vec<u8>>, String> {
        let Some(data) = accessor.data.as_ref().filter(|data| !data.uri.is_empty()) else { return Ok(None) };
        let Some(length) = data.byte_length else { return Ok(None) };
        if !self.files.contains_key(&data.uri) {
            let path = self.root.join(&data.uri);
            let bytes = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            self.files.insert(data.uri.clone(), bytes);
        }
        let file = self.files.get(&data.uri).ok_or_else(|| format!("{} not loaded", data.uri))?;
        let start = data.byte_offset as usize;
        let end = start + length as usize;
        file.get(start..end).map(<[u8]>::to_vec).map(Some).ok_or_else(|| format!("{} has no bytes {start}..{end}", data.uri))
    }
}

struct Section {
    offset: u32,
    length: u32,
}

pub(crate) fn bake(primitive: &Primitive, reader: &mut SliceReader) -> Result<Option<Vec<u8>>, String> {
    let Some(positions) = read_attribute(primitive, "position", reader)?.map(|bytes| to_floats(&bytes)) else { return Ok(None) };
    let normals = read_attribute(primitive, "normal", reader)?.map(|bytes| to_floats(&bytes));
    let uvs = read_attribute(primitive, "texCoord", reader)?.map(|bytes| to_floats(&bytes));
    let colors = read_attribute(primitive, "color", reader)?.map(|bytes| to_floats(&bytes));
    let tangents = read_attribute(primitive, "tangent", reader)?.map(|bytes| to_floats(&bytes));
    let indices = match primitive.indices.as_ref() {
        Some(accessor) => reader.read(accessor)?.map(|bytes| to_indices(&bytes, accessor.component_type == "u16")),
        None => None,
    };
    let count = positions.len() / 3;
    let indices = indices.unwrap_or_else(|| (0..count as u32).collect());
    if count == 0 || indices.is_empty() {
        return Ok(Some(encode(0, 0, [0.0; 6], &[])));
    }
    let has_uvs = uvs.as_ref().is_some_and(|values| values.len() >= count * 2);
    let uv_values = match uvs {
        Some(values) if has_uvs => values,
        _ => vec![0.0; count * 2],
    };
    let color_bytes = build_colors(colors.as_deref(), count);
    let sections: [Vec<u8>; SECTION_COUNT] = [
        floats_to_bytes(&positions),
        normals.as_deref().map(floats_to_bytes).unwrap_or_default(),
        floats_to_bytes(&uv_values),
        tangents.as_deref().map(floats_to_bytes).unwrap_or_default(),
        color_bytes,
        indices.iter().flat_map(|index| index.to_le_bytes()).collect(),
    ];
    let flags = if has_uvs { FLAG_ORIENT_WITH_UVS } else { 0 };
    Ok(Some(encode(count as u32, flags, find_bounds(&positions), &sections)))
}

fn read_attribute(primitive: &Primitive, kind: &str, reader: &mut SliceReader) -> Result<Option<Vec<u8>>, String> {
    let Some(attribute) = primitive.attributes.iter().find(|attribute| attribute.semantic.kind == kind && attribute.semantic.set == 0) else {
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

fn find_bounds(positions: &[f32]) -> [f32; 6] {
    let mut bounds = [f32::MAX, f32::MAX, f32::MAX, -f32::MAX, -f32::MAX, -f32::MAX];
    for (index, &value) in positions.iter().enumerate() {
        let axis = index % 3;
        bounds[axis] = java_min(bounds[axis], value);
        bounds[axis + 3] = java_max(bounds[axis + 3], value);
    }
    bounds
}

fn java_min(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        return a;
    }
    if a == 0.0 && b == 0.0 && b.is_sign_negative() {
        return b;
    }
    if a <= b { a } else { b }
}

fn java_max(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        return a;
    }
    if a == 0.0 && b == 0.0 && a.is_sign_negative() {
        return b;
    }
    if a >= b { a } else { b }
}

fn encode(count: u32, flags: u32, bounds: [f32; 6], sections: &[Vec<u8>]) -> Vec<u8> {
    let mut placed = Vec::with_capacity(SECTION_COUNT);
    let mut offset = HEADER_BYTES;
    for index in 0..SECTION_COUNT {
        let length = sections.get(index).map_or(0, Vec::len);
        placed.push(Section { offset: if length == 0 { 0 } else { offset as u32 }, length: length as u32 });
        offset += length;
    }
    let mut out = Vec::with_capacity(offset);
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
    out
}

fn to_floats(bytes: &[u8]) -> Vec<f32> {
    bytes.chunks_exact(4).map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])).collect()
}

fn to_indices(bytes: &[u8], is_u16: bool) -> Vec<u32> {
    if is_u16 {
        return bytes.chunks_exact(2).map(|chunk| u32::from(u16::from_le_bytes([chunk[0], chunk[1]]))).collect();
    }
    bytes.chunks_exact(4).map(|chunk| u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])).collect()
}

fn floats_to_bytes(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|value| value.to_le_bytes()).collect()
}
