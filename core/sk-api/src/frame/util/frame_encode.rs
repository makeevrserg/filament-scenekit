use sk_core::lsystem::model::LSystem;
use sk_core::motion::model::ModuleMotion;
use sk_core::motion::util::SLOT_MODULE_SCALE;
use sk_core::scene::model::{ModuleOutput, Scene};

pub(crate) const NODE_ROW_BYTES: usize = 16 * size_of::<f32>();
pub(crate) const COLOR_ROW_BYTES: usize = 4 * size_of::<f32>();
const BASIS_FLOATS: usize = 12;
const BASIS_BYTES: usize = BASIS_FLOATS * size_of::<f32>();
const UNIT_SCALE: [f32; 3] = [1.0; 3];
const CHUNK_FLOATS: usize = 16;

fn write_le_floats(target: &mut [u8], values: &[f32]) {
    let (slots, _) = target.as_chunks_mut::<{ size_of::<f32>() }>();
    for (slot, value) in slots.iter_mut().zip(values) {
        *slot = value.to_le_bytes();
    }
}

fn store_chunk(target: &mut [u8], values: &[f32], already_changed: bool) -> bool {
    if already_changed {
        write_le_floats(target, values);
        return true;
    }
    let mut bytes = [0u8; CHUNK_FLOATS * size_of::<f32>()];
    let encoded = &mut bytes[..target.len()];
    write_le_floats(encoded, values);
    if target == encoded {
        return false;
    }
    target.copy_from_slice(encoded);
    true
}

pub(crate) fn store_rows<const N: usize>(
    out: &mut [u8],
    rows: impl Iterator<Item = [f32; N]>,
) -> bool {
    const {
        assert!(N <= CHUNK_FLOATS);
    }
    out.chunks_exact_mut(N * size_of::<f32>())
        .zip(rows)
        .fold(false, |overwritten, (target, row)| {
            store_chunk(target, &row, overwritten)
        })
}

pub(crate) fn store_floats(out: &mut [u8], values: &[f32]) -> bool {
    let chunk_bytes = CHUNK_FLOATS * size_of::<f32>();
    out.chunks_mut(chunk_bytes)
        .zip(values.chunks(CHUNK_FLOATS))
        .fold(false, |overwritten, (target, chunk)| {
            store_chunk(target, chunk, overwritten)
        })
}

pub(crate) fn update_module_basis(basis: &mut Vec<u32>, transform_bytes: &[u8]) -> bool {
    let (rows, _) = transform_bytes.as_chunks::<NODE_ROW_BYTES>();
    let expected_len = rows.len() * BASIS_FLOATS;
    let has_matching_len = !basis.is_empty() && basis.len() == expected_len;
    if !has_matching_len {
        basis.clear();
        basis.reserve(expected_len);
        for row in rows {
            let (words, _) = row[..BASIS_BYTES].as_chunks::<{ size_of::<u32>() }>();
            for word in words {
                basis.push(u32::from_le_bytes(*word));
            }
        }
        return false;
    }
    let mut unchanged = true;
    for (row_index, row) in rows.iter().enumerate() {
        let row_basis = &mut basis[row_index * BASIS_FLOATS..(row_index + 1) * BASIS_FLOATS];
        let (words, _) = row[..BASIS_BYTES].as_chunks::<{ size_of::<u32>() }>();
        for (stored, word) in row_basis.iter_mut().zip(words) {
            let next = u32::from_le_bytes(*word);
            if *stored != next {
                *stored = next;
                unchanged = false;
            }
        }
    }
    unchanged
}

pub(crate) fn scale_columns(mut transform: [f32; 16], scale: Option<[f32; 3]>) -> [f32; 16] {
    let Some(scale) = scale else {
        return transform;
    };
    for (column, factor) in scale.iter().enumerate() {
        for value in &mut transform[column * 4..column * 4 + 4] {
            *value *= factor;
        }
    }
    transform
}

pub(crate) fn select_motion_uniforms(
    motion: &ModuleMotion,
    scale: Option<[f32; 3]>,
) -> impl Iterator<Item = [f32; 4]> + '_ {
    let [scale_x, scale_y, scale_z] = scale.unwrap_or(UNIT_SCALE);
    motion.uniforms.iter().enumerate().map(move |(slot, row)| {
        if slot == SLOT_MODULE_SCALE {
            [scale_x, scale_y, scale_z, 0.0]
        } else {
            *row
        }
    })
}

fn compute_motion_bytes(module: &ModuleOutput) -> usize {
    module.motion.as_ref().map_or(0, |motion| {
        motion.table.len() * size_of::<f32>() + motion.uniforms.len() * COLOR_ROW_BYTES
    })
}

pub(crate) fn measure_layout(layout: &mut Vec<usize>, scene: &Scene, module_colors: bool) -> usize {
    layout.clear();
    let color_row = if module_colors { COLOR_ROW_BYTES } else { 0 };
    let node_bytes = scene.node_worlds().len() * NODE_ROW_BYTES;
    layout.push(node_bytes);
    for generator in scene.generators() {
        layout.push(generator.modules.len());
        for module in &generator.modules {
            layout.push(module.transforms.len() * NODE_ROW_BYTES);
            layout.push(module.transforms.len() * color_row);
            layout.push(compute_motion_bytes(module));
        }
    }
    for output in scene.select_lsystem_outputs() {
        let rows = scene
            .find_lsystem(&output.id)
            .and_then(LSystem::pulses)
            .map(|table| table.rows.len() * size_of::<f32>());
        layout.push(rows.map_or(0, |bytes| bytes + 1));
    }
    let modules = scene
        .generators()
        .iter()
        .flat_map(|generator| &generator.modules);
    let module_bytes: usize = modules
        .map(|module| {
            module.transforms.len() * (NODE_ROW_BYTES + color_row) + compute_motion_bytes(module)
        })
        .sum();
    let pulses = scene
        .select_lsystem_outputs()
        .iter()
        .filter_map(|output| scene.find_lsystem(&output.id).and_then(LSystem::pulses));
    let pulse_bytes: usize = pulses
        .map(|table| table.rows.len() * size_of::<f32>())
        .sum();
    node_bytes + module_bytes + pulse_bytes
}
