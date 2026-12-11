mod datablock;
mod view;

use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

use sk_core::Prepared;
use sk_core::manifest::{BindingDef, Camera, Image, Light, Manifest, Node};

use crate::v1::{
    BindingDesc, CameraDesc, ChoiceBinding, FlagBinding, LSystemDesc, LightDesc, LightType, NodeDesc, NodeKind, NumberBinding, Rgb, SceneDescription,
    TriggerBinding, binding_desc,
};

const DEFAULT_COLOR: Rgb = Rgb { r: 1.0, g: 1.0, b: 1.0 };
const DEFAULT_NUMBER_MAX: f64 = 1.0;
const DEFAULT_NEAR: f32 = 0.1;
const DEFAULT_FAR: f32 = 1000.0;
const DEFAULT_APERTURE: f32 = 16.0;

pub(crate) fn build(prepared: &Prepared) -> SceneDescription {
    let manifest = prepared.manifest();
    let lookup = Lookup::build(manifest);
    SceneDescription {
        nodes: manifest.nodes.iter().map(|node| describe_node(node, &lookup)).collect(),
        datablocks: manifest.datablocks.iter().map(datablock::describe_datablock).collect(),
        lights: manifest.lights.iter().map(describe_light).collect(),
        cameras: manifest.cameras.iter().map(describe_camera).collect(),
        camera_node: find_camera_node(manifest),
        view: Some(view::describe_view(&manifest.render_settings)),
        environment: Some(view::describe_environment(&manifest.scene.environments)),
        bindings: manifest.bindings.iter().filter_map(describe_binding).collect(),
        texture_uris: resolve_texture_uris(manifest, |image| image.uri.clone()),
        baked_texture_uris: resolve_texture_uris(manifest, |image| image.baked.clone()),
        baked_astc_texture_uris: resolve_texture_uris(manifest, |image| image.baked_astc.clone()),
        lsystems: describe_lsystems(manifest),
        property_pointers: prepared.select_property_pointers().map(str::to_string).collect(),
    }
}

struct Lookup<'a> {
    datablocks: HashMap<&'a str, usize>,
    lights: HashMap<&'a str, usize>,
    cameras: HashMap<&'a str, usize>,
    cloner_sources: HashSet<&'a str>,
}

impl<'a> Lookup<'a> {
    fn build(manifest: &'a Manifest) -> Self {
        Self {
            datablocks: index_by_id(manifest.datablocks.iter().map(|block| block.uid.as_str())),
            lights: index_by_id(manifest.lights.iter().map(|light| light.id.as_str())),
            cameras: index_by_id(manifest.cameras.iter().map(|camera| camera.id.as_str())),
            cloner_sources: manifest
                .generators
                .iter()
                .filter_map(|generator| generator.cloner.as_ref())
                .flat_map(|cloner| cloner.sources.iter().map(String::as_str))
                .collect(),
        }
    }
}

fn index_by_id<'a>(ids: impl Iterator<Item = &'a str>) -> HashMap<&'a str, usize> {
    ids.enumerate().map(|(index, id)| (id, index)).collect()
}

fn find_index(indexes: &HashMap<&str, usize>, id: Option<&str>) -> Option<u32> {
    indexes.get(id?).map(|&index| index as u32)
}

fn describe_node(node: &Node, lookup: &Lookup) -> NodeDesc {
    NodeDesc {
        uid: node.uid.clone(),
        kind: i32::from(select_node_kind(&node.kind)),
        name: node.name.clone(),
        datablock: find_index(&lookup.datablocks, node.datablock.as_deref()),
        light: find_index(&lookup.lights, node.light.as_deref()),
        camera: find_index(&lookup.cameras, node.camera.as_deref()),
        cloner_source: lookup.cloner_sources.contains(node.uid.as_str()),
    }
}

fn select_node_kind(kind: &str) -> NodeKind {
    match kind {
        "mesh" => NodeKind::Mesh,
        "light" => NodeKind::Light,
        "camera" => NodeKind::Camera,
        _ => NodeKind::Other,
    }
}

fn find_camera_node(manifest: &Manifest) -> Option<u32> {
    let is_active = |node: &Node| node.kind == "camera" && node.camera == manifest.active_camera;
    let position = manifest.nodes.iter().position(is_active).or_else(|| manifest.nodes.iter().position(|node| node.kind == "camera"));
    position.map(|index| index as u32)
}

fn describe_light(light: &Light) -> LightDesc {
    let light_type = select_light_type(light.light_type.as_deref());
    LightDesc {
        id: light.id.clone(),
        light_type: i32::from(light_type),
        color: Some(resolve_light_color(&light.color)),
        intensity: light.intensity,
        range: light.range,
        inner_cone: light.inner_cone_angle,
        outer_cone: light.outer_cone_angle.unwrap_or((PI / 4.0) as f32),
        cast_shadows: light.cast_shadows.unwrap_or(light_type == LightType::Directional),
    }
}

fn select_light_type(light_type: Option<&str>) -> LightType {
    match light_type {
        None | Some("point") => LightType::Point,
        Some("spot") => LightType::Spot,
        Some(_) => LightType::Directional,
    }
}

fn resolve_light_color(color: &[f32]) -> Rgb {
    match color {
        [r, g, b, ..] => Rgb { r: *r, g: *g, b: *b },
        _ => DEFAULT_COLOR,
    }
}

fn describe_camera(camera: &Camera) -> CameraDesc {
    CameraDesc {
        id: camera.id.clone(),
        yfov: camera.yfov.unwrap_or((PI / 3.0) as f32),
        near: camera.znear.unwrap_or(DEFAULT_NEAR),
        far: camera.zfar.unwrap_or(DEFAULT_FAR),
        aperture: camera.aperture.unwrap_or(DEFAULT_APERTURE),
    }
}

fn describe_binding(binding: &BindingDef) -> Option<BindingDesc> {
    let value = &binding.default.value;
    let kind = match binding.kind.as_str() {
        "number" => binding_desc::Kind::Number(describe_number_binding(binding)),
        "bool" => binding_desc::Kind::Flag(FlagBinding { initial: value.as_bool().unwrap_or(false) }),
        "trigger" => binding_desc::Kind::Trigger(TriggerBinding {}),
        "enum" => binding_desc::Kind::Choice(ChoiceBinding { initial: value.as_str().unwrap_or_default().to_string(), options: binding.options.clone() }),
        _ => return None,
    };
    Some(BindingDesc { name: binding.id.clone(), kind: Some(kind) })
}

fn describe_number_binding(binding: &BindingDef) -> NumberBinding {
    let initial = binding.default.value.as_f64().unwrap_or(0.0);
    let min = binding.min.unwrap_or(0.0);
    let max = binding.max.unwrap_or(if initial > DEFAULT_NUMBER_MAX { initial * 2.0 } else { DEFAULT_NUMBER_MAX });
    NumberBinding { initial, min, max: if max > min { max } else { min + DEFAULT_NUMBER_MAX } }
}

fn resolve_texture_uris(manifest: &Manifest, select_uri: impl Fn(&Image) -> Option<String>) -> Vec<String> {
    manifest
        .textures
        .iter()
        .map(|texture| {
            let image = texture.source.and_then(|source| manifest.images.get(source));
            image.and_then(&select_uri).unwrap_or_default()
        })
        .collect()
}

fn describe_lsystems(manifest: &Manifest) -> Vec<LSystemDesc> {
    manifest
        .generators
        .iter()
        .filter(|generator| generator.kind == "lsystem")
        .map(|generator| {
            let trunk = generator.lsystem.render.material.as_deref();
            LSystemDesc {
                id: generator.id.clone(),
                trunk_material: trunk.map(str::to_string),
                pen_materials: generator.lsystem.pens.values().filter_map(|pen| pen.material.as_deref().or(trunk)).map(str::to_string).collect(),
            }
        })
        .collect()
}
