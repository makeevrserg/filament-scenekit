use crate::lsystem::model::{Frame, LSystem};
use crate::lsystem::util::{advance_emitter, build_empty_lsystem};
use crate::manifest::model::{Generator, ModulesDistribution};
use crate::math::model::{Mat4, Quat, Transform, Vec3};
use crate::math::util::{build_mat4_from_trs, compute_length, cross, normalize};
use crate::noise::util::hash01;
use crate::scene::model::GeneratorOutput;
use crate::scene::util::{build_empty_module_output, replace_text};
use std::collections::HashMap;
use std::ops::Add as _;

fn build_quat_from_basis(x_axis: Vec3, y_axis: Vec3, z_axis: Vec3) -> Quat {
    let m00 = x_axis[0];
    let m11 = y_axis[1];
    let m22 = z_axis[2];
    let trace = m00 + m11 + m22;
    let quat = if trace > 0.0 {
        let scale = trace.add(1.0).sqrt() * 2.0;
        Quat {
            w: 0.25 * scale,
            x: (y_axis[2] - z_axis[1]) / scale,
            y: (z_axis[0] - x_axis[2]) / scale,
            z: (x_axis[1] - y_axis[0]) / scale,
        }
    } else if m00 > m11 && m00 > m22 {
        let diag = 1.0 + m00 - m11 - m22;
        let scale = diag.sqrt() * 2.0;
        Quat {
            w: (y_axis[2] - z_axis[1]) / scale,
            x: 0.25 * scale,
            y: (y_axis[0] + x_axis[1]) / scale,
            z: (z_axis[0] + x_axis[2]) / scale,
        }
    } else if m11 > m22 {
        let diag = 1.0 + m11 - m00 - m22;
        let scale = diag.sqrt() * 2.0;
        Quat {
            w: (z_axis[0] - x_axis[2]) / scale,
            x: (y_axis[0] + x_axis[1]) / scale,
            y: 0.25 * scale,
            z: (z_axis[1] + y_axis[2]) / scale,
        }
    } else {
        let diag = 1.0 + m22 - m00 - m11;
        let scale = diag.sqrt() * 2.0;
        Quat {
            w: (x_axis[1] - y_axis[0]) / scale,
            x: (z_axis[0] + x_axis[2]) / scale,
            y: (z_axis[1] + y_axis[2]) / scale,
            z: 0.25 * scale,
        }
    };
    quat.normalize()
}

fn compute_frame_rotation(frame: &Frame) -> Quat {
    let y_axis = frame.heading;
    let z_axis = frame.up;
    let x_axis = cross(y_axis, z_axis);
    build_quat_from_basis(x_axis, y_axis, z_axis)
}

pub(crate) fn update_system_output(
    def: &Generator,
    node: &str,
    systems: &mut HashMap<String, LSystem>,
    time: f64,
    output: &mut GeneratorOutput,
) -> bool {
    let system = systems
        .entry(def.id.clone())
        .or_insert_with(build_empty_lsystem);
    let is_tree_changed = system.update(&def.lsystem);
    let reach = system.drawing.length;
    advance_emitter(&mut system.emitter, def.lsystem.pulse.as_ref(), time, reach);
    let is_uninitialized = output.id != def.id
        || output.node != node
        || output.modules.len() != def.lsystem.modules.len();
    if !is_tree_changed && !is_uninitialized {
        return false;
    }
    output
        .modules
        .resize_with(def.lsystem.modules.len(), build_empty_module_output);
    for (module, (symbol, binding)) in output.modules.iter_mut().zip(&def.lsystem.modules) {
        let target_char = symbol.chars().next().unwrap_or(' ');
        let frames = system
            .drawing
            .frames
            .iter()
            .filter(|frame| frame.symbol == target_char);
        module.transforms.clear();
        module.transforms.extend(frames.map(|frame| {
            let rotation = if binding.align == "world" {
                Quat::IDENTITY
            } else {
                compute_frame_rotation(frame)
            };
            build_mat4_from_trs(frame.position, rotation, frame.scale).0
        }));
        replace_text(&mut module.symbol, symbol);
        replace_text(&mut module.datablock, &binding.datablock);
        module.scale_slot = None;
    }
    replace_text(&mut output.id, &def.id);
    replace_text(&mut output.node, node);
    true
}

pub(crate) fn write_module_layout(
    distribution: &ModulesDistribution,
    systems: &HashMap<String, LSystem>,
    to_cloner: &Mat4,
    out: &mut Vec<Transform>,
) {
    let Some(system) = systems.get(&distribution.generator) else {
        return;
    };
    let matching: Vec<&Frame> = system
        .drawing
        .frames
        .iter()
        .filter(|frame| {
            distribution
                .symbols
                .iter()
                .any(|symbol| symbol.starts_with(frame.symbol))
        })
        .collect();
    let mut candidate_indices: Vec<usize> = (0..matching.len()).collect();
    let count = distribution.count as usize;
    if count < candidate_indices.len() {
        candidate_indices.sort_by(|left, right| {
            let left_key = hash01(distribution.seed, *left as u64, 0x6d0d);
            let right_key = hash01(distribution.seed, *right as u64, 0x6d0d);
            left_key.total_cmp(&right_key)
        });
        candidate_indices.truncate(count);
        candidate_indices.sort_unstable();
    }
    let matrix = &to_cloner.0;
    let columns = [
        [matrix[0], matrix[1], matrix[2]],
        [matrix[4], matrix[5], matrix[6]],
        [matrix[8], matrix[9], matrix[10]],
    ];
    let scale = columns.map(compute_length);
    let basis = columns.map(|column| normalize(column).unwrap_or([0.0; 3]));
    let rotation = build_quat_from_basis(basis[0], basis[1], basis[2]);
    out.extend(candidate_indices.into_iter().map(|index| {
        let frame = matching[index];
        let scaled = [
            frame.scale[0] * scale[0],
            frame.scale[1] * scale[1],
            frame.scale[2] * scale[2],
        ];
        Transform {
            position: to_cloner.transform_point(frame.position),
            rotation: rotation * compute_frame_rotation(frame),
            scale: scaled,
        }
    }));
}
