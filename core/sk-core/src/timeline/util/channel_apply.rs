use crate::manifest::model::{Distribution, EffectorParams, Field, Manifest, Node, Plain, Shape};
use crate::math::model::{Quat, Vec3};
use crate::math::util::build_quat_from_axis_angle;
use crate::timeline::model::RawSections;
use crate::value::model::Value;
use crate::value::util::find_value_from_json;
use serde_json::Value as Json;
use std::collections::HashMap;

fn format_camel_case(part: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for ch in part.chars() {
        if ch == '_' {
            upper = true;
        } else if upper {
            out.extend(ch.to_uppercase());
            upper = false;
        } else {
            out.push(ch);
        }
    }
    out
}

fn compute_euler_xyz_from_quat(quat: [f32; 4]) -> Vec3 {
    let [x, y, z, w] = quat;
    let m02 = 2.0 * (x * z + y * w);
    let euler_y = m02.clamp(-1.0, 1.0).asin();
    if m02.abs() < 0.999_999 {
        let euler_x = (-2.0 * (y * z - x * w)).atan2(1.0 - 2.0 * (x * x + y * y));
        let euler_z = (-2.0 * (x * y - z * w)).atan2(1.0 - 2.0 * (y * y + z * z));
        [euler_x, euler_y, euler_z]
    } else {
        let euler_x = (2.0 * (y * z + x * w)).atan2(1.0 - 2.0 * (x * x + z * z));
        [euler_x, euler_y, 0.0]
    }
}

fn resolve_node_euler(node: &Node) -> Vec3 {
    node.rotation_euler
        .unwrap_or_else(|| compute_euler_xyz_from_quat(node.rotation))
}

fn find_node_base_value(manifest: &Manifest, id: &str, path: &str) -> Option<Value> {
    let node = manifest.nodes.iter().find(|entry| entry.uid == id)?;
    let (head, axis) = match path.split_once('/') {
        Some((prefix, suffix)) => (prefix, suffix.parse::<usize>().ok()),
        None => (path, None),
    };
    let vector = match head {
        "translation" => node.translation,
        "scale" => node.scale,
        "rotation" => resolve_node_euler(node),
        "visible" => return Some(Value::Bool(node.visible)),
        _ => return None,
    };
    Some(match axis {
        Some(axis_index) if axis_index < 3 => Value::Number(f64::from(vector[axis_index])),
        _ => Value::Vector(
            vector
                .iter()
                .map(|component| f64::from(*component))
                .collect(),
        ),
    })
}

fn find_render_settings_value(manifest: &Manifest, id: &str, path: &str) -> Option<Value> {
    let mut current = &manifest.render_settings;
    let joined = if id.is_empty() {
        path.to_string()
    } else {
        format!("{id}/{path}")
    };
    for part in joined.split('/').filter(|segment| !segment.is_empty()) {
        let camel = format_camel_case(part);
        current = current.get(camel.as_str()).or_else(|| current.get(part))?;
    }
    find_value_from_json(current)
}

fn apply_plain_property(plain: &mut Plain, path: &str, value: f32) {
    let find_axis = |prefix: &str| {
        path.strip_prefix(prefix)
            .and_then(|axis_text| axis_text.parse::<usize>().ok())
            .filter(|&axis| axis < 3)
    };
    if path == "strength" {
        plain.strength = value;
    } else if path == "scale" {
        plain.scale = value;
    } else if let Some(axis) = find_axis("position/") {
        plain.position[axis] = value;
    } else if let Some(axis) = find_axis("rotation/") {
        plain.rotation[axis] = value;
    }
}

fn apply_effector_property(params: &mut EffectorParams, path: &str, value: f32) {
    let path = path.strip_prefix("params/").unwrap_or(path);
    match params {
        EffectorParams::Plain(plain) => apply_plain_property(plain, path, value),
        EffectorParams::Random(random) => match path {
            "noise/evolution" => random.noise.evolution = value,
            "noise/scale" => random.noise.scale = value,
            _ => apply_plain_property(&mut random.plain, path, value),
        },
        EffectorParams::Attract(attract) => match path {
            "strength" => attract.strength = value,
            "spread" => attract.spread = value,
            _ => {}
        },
        EffectorParams::PushApart(push) => match path {
            "strength" => push.strength = value,
            "distance" => push.distance = value,
            _ => {}
        },
        EffectorParams::Curl(curl) => match path {
            "travel" => curl.travel = value,
            "timeScale" => curl.time_scale = value,
            "follow" => curl.follow = value,
            "life" => curl.life = value,
            "scale" => curl.scale = value,
            _ => {}
        },
        EffectorParams::Unsupported => {}
    }
}

fn apply_field_property(field: &mut Field, path: &str, value: f32) {
    let remap = &mut field.remap;
    match path {
        "remap/min" => remap.min = value,
        "remap/max" => remap.max = value,
        "remap/strength" => remap.strength = value,
        "remap/multiplier" => remap.multiplier = value,
        "remap/innerOffset" => remap.inner_offset = value,
        "shape/radius" => {
            if let Shape::Sphere(sphere) = &mut field.shape {
                sphere.radius = value;
            }
        }
        _ => {}
    }
}

fn apply_node_property(
    manifest: &mut Manifest,
    node_index: usize,
    path: &str,
    value: &Value,
    euler: &mut HashMap<usize, Vec3>,
) {
    let number = value.to_number() as f32;
    let (head, axis) = match path.split_once('/') {
        Some((prefix, suffix)) => (
            prefix,
            suffix.parse::<usize>().ok().filter(|&slot| slot < 3),
        ),
        None => (path, None),
    };
    let components = value.to_components();
    let node = &mut manifest.nodes[node_index];
    let write_vec = |target: &mut Vec3| match axis {
        Some(slot) => target[slot] = number,
        None if components.len() >= 3 => {
            for slot in 0..3 {
                target[slot] = components[slot] as f32;
            }
        }
        None => *target = [number; 3],
    };
    match head {
        "translation" => write_vec(&mut node.translation),
        "scale" => write_vec(&mut node.scale),
        "rotation" => {
            let base = resolve_node_euler(node);
            write_vec(euler.entry(node_index).or_insert(base));
        }
        "visible" => node.visible = value.is_truthy(),
        _ => {}
    }
}

fn apply_generator_property(manifest: &mut Manifest, id: &str, path: &str, value: &Value) {
    if let Some(generator) = manifest
        .generators
        .iter_mut()
        .find(|entry| entry.id == id && entry.kind == "lsystem")
    {
        generator.lsystem.apply_property(path, value);
        return;
    }
    let Some(cloner) = manifest
        .generators
        .iter_mut()
        .find(|entry| entry.id == id)
        .and_then(|entry| entry.cloner.as_mut())
    else {
        return;
    };
    if let Distribution::Grid(grid) = &mut cloner.distribution
        && let Some(axis) = path
            .strip_prefix("cloner/distribution/size/")
            .and_then(|axis_text| axis_text.parse::<usize>().ok())
        && axis < 3
    {
        grid.size[axis] = value.to_number() as f32;
    }
}

fn build_quat_from_euler(angles: Vec3, order: &str) -> Quat {
    let build_axis = |axis: char| match axis {
        'x' | 'X' => build_quat_from_axis_angle([1.0, 0.0, 0.0], angles[0]),
        'y' | 'Y' => build_quat_from_axis_angle([0.0, 1.0, 0.0], angles[1]),
        _ => build_quat_from_axis_angle([0.0, 0.0, 1.0], angles[2]),
    };
    let mut chars = order.chars();
    let first = chars.next().unwrap_or('x');
    let second = chars.next().unwrap_or('y');
    let third = chars.next().unwrap_or('z');
    build_axis(first) * build_axis(second) * build_axis(third)
}

pub(crate) fn find_base_value(
    manifest: &Manifest,
    raw: &RawSections,
    target: &str,
    path: &str,
) -> Option<Value> {
    let mut segments = target.trim_start_matches('/').splitn(2, '/');
    let kind = segments.next()?;
    let id = segments.next().unwrap_or("");
    if kind == "node" {
        return find_node_base_value(manifest, id, path);
    }
    if kind == "render_settings" {
        return find_render_settings_value(manifest, id, path);
    }
    let id_field = if kind == "datablocks" { "uid" } else { "id" };
    let mut current = raw
        .find_section(kind)?
        .as_array()?
        .iter()
        .find(|entry| entry.get(id_field).and_then(Json::as_str) == Some(id))?;
    for part in path.split('/').filter(|segment| !segment.is_empty()) {
        current = match current {
            Json::Array(items) => items.get(part.parse::<usize>().ok()?)?,
            other => other.get(part)?,
        };
    }
    find_value_from_json(current)
}

pub(crate) fn apply_channel_value(
    manifest: &mut Manifest,
    target: &str,
    path: &str,
    value: &Value,
    euler: &mut HashMap<usize, Vec3>,
    nodes: &HashMap<String, usize>,
) {
    let mut segments = target.trim_start_matches('/').splitn(2, '/');
    let (Some(kind), Some(id)) = (segments.next(), segments.next()) else {
        return;
    };
    let number = value.to_number() as f32;
    match kind {
        "node" => {
            if let Some(&node_index) = nodes.get(id) {
                apply_node_property(manifest, node_index, path, value, euler);
            }
        }
        "effectors" => {
            if let Some(effector) = manifest.effectors.iter_mut().find(|entry| entry.id == id) {
                apply_effector_property(&mut effector.params, path, number);
            }
        }
        "fields" => {
            if let Some(field) = manifest.fields.iter_mut().find(|entry| entry.id == id) {
                apply_field_property(field, path, number);
            }
        }
        "generators" => apply_generator_property(manifest, id, path, value),
        _ => {}
    }
}

pub(crate) fn apply_euler_rotations(manifest: &mut Manifest, euler: HashMap<usize, Vec3>) {
    for (node_index, angles) in euler {
        let node = &mut manifest.nodes[node_index];
        let order = node.rotation_order.as_deref().unwrap_or("xyz");
        let quat = build_quat_from_euler(angles, order);
        node.rotation = [quat.x, quat.y, quat.z, quat.w];
    }
}
