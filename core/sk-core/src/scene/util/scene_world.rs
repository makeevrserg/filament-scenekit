use crate::manifest::model::{Manifest, Node, Procedural};
use crate::math::model::{Mat4, Quat, Vec3};
use crate::math::util::build_mat4_from_trs;
use crate::procedural::util::find_plane_size_axis;
use crate::scene::model::Index;

fn resolve_world_matrix(
    manifest: &Manifest,
    index: &Index,
    node_index: usize,
    worlds: &mut [Option<Mat4>],
    depth: usize,
) -> Mat4 {
    if let Some(world) = worlds[node_index] {
        return world;
    }
    let local = compute_local_matrix(&manifest.nodes[node_index]);
    let world = match index.parents[node_index] {
        Some(parent) if depth < manifest.nodes.len() => {
            resolve_world_matrix(manifest, index, parent, worlds, depth + 1) * local
        }
        _ => local,
    };
    worlds[node_index] = Some(world);
    world
}

pub(crate) fn compute_local_matrix(node: &Node) -> Mat4 {
    build_mat4_from_trs(
        node.translation,
        Quat::from(node.rotation).normalize(),
        node.scale,
    )
}

pub(crate) fn compute_node_worlds(manifest: &Manifest, index: &Index) -> Vec<Mat4> {
    let mut worlds: Vec<Option<Mat4>> = vec![None; manifest.nodes.len()];
    for node_index in 0..manifest.nodes.len() {
        resolve_world_matrix(manifest, index, node_index, &mut worlds, 0);
    }
    worlds
        .into_iter()
        .map(|world| world.unwrap_or(Mat4::IDENTITY))
        .collect()
}

pub(crate) fn compute_node_visibility(manifest: &Manifest, index: &Index) -> Vec<u8> {
    let nodes = &manifest.nodes;
    (0..nodes.len())
        .map(|start| {
            let mut current = Some(start);
            let mut hops = 0;
            while let Some(node_index) = current {
                if !nodes[node_index].visible || hops > nodes.len() {
                    return 0;
                }
                current = index.parents[node_index];
                hops += 1;
            }
            1
        })
        .collect()
}

pub(crate) fn update_procedural_scale(
    procedural: &Procedural,
    property: &str,
    value: f32,
    scale: &mut Vec3,
) {
    match procedural {
        Procedural::Sphere(sphere) if property == "procedural/radius" => {
            if sphere.radius > 0.0 {
                scale.fill(value / sphere.radius);
            }
        }
        Procedural::Plane(plane) => {
            let Some(size_index) = property
                .strip_prefix("procedural/size/")
                .and_then(|axis_text| axis_text.parse::<usize>().ok())
            else {
                return;
            };
            let Some(&base) = plane.size.get(size_index) else {
                return;
            };
            let Some(axis) = find_plane_size_axis(&plane.orientation, size_index) else {
                return;
            };
            if base > 0.0 {
                scale[axis] = value / base;
            }
        }
        _ => {}
    }
}
