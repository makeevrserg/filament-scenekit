use crate::manifest::model::{Manifest, Node, Procedural};
use crate::math::model::{Mat4, Quat, Vec3};
use crate::math::util::build_mat4_from_trs;
use crate::procedural::util::find_plane_size_axis;
use crate::scene::model::Index;

pub(crate) fn compute_local_matrix(node: &Node) -> Mat4 {
    build_mat4_from_trs(
        node.translation,
        Quat::from(node.rotation).normalize(),
        node.scale,
    )
}

pub(crate) fn compute_node_worlds(manifest: &Manifest, index: &Index, worlds: &mut Vec<Mat4>) {
    worlds.resize(manifest.nodes.len(), Mat4::IDENTITY);
    for &node_index in &index.topo_order {
        let local = compute_local_matrix(&manifest.nodes[node_index]);
        worlds[node_index] = match index.parents[node_index] {
            Some(parent) => worlds[parent] * local,
            None => local,
        };
    }
}

pub(crate) fn compute_node_visibility(manifest: &Manifest, index: &Index, visible: &mut Vec<u8>) {
    visible.resize(manifest.nodes.len(), 0);
    for &node_index in &index.topo_order {
        let parent_visible = index.parents[node_index].map_or(1, |parent| visible[parent]);
        visible[node_index] = u8::from(parent_visible != 0 && manifest.nodes[node_index].visible);
    }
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
