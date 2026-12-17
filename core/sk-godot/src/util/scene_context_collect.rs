use crate::model::{AuditSceneContext, ScriptValueError};
use crate::util::{ObjectExt, VarDictionaryExt, VariantExt, resolve_cloner_sources};
use godot::builtin::{GString, NodePath, StringName, Variant, VariantType};
use godot::classes::{Animation, AnimationPlayer, Node, Object};
use godot::meta::ToGodot;
use godot::obj::Gd;
use std::collections::{HashMap, HashSet};

const NODE_TRANSFORM_PROPS: [&str; 5] = ["position", "rotation", "scale", "visible", "translation"];

pub(crate) fn build_empty_scene_context() -> AuditSceneContext {
    AuditSceneContext {
        has_scene: false,
        has_ibl: false,
        meshes: Vec::new(),
        cloners: Vec::new(),
        lights: Vec::new(),
        lsystems: Vec::new(),
        cloner_source_meshes: HashSet::new(),
        lsystem_module_datablocks: HashSet::new(),
        animated_nodes: HashSet::new(),
        animated_props: HashMap::new(),
    }
}

fn is_node_transform_prop(prop: &str) -> bool {
    NODE_TRANSFORM_PROPS.iter().any(|name| {
        prop == *name
            || prop.starts_with(&format!("{name}."))
            || prop.starts_with(&format!("{name}/"))
    })
}

fn record_animated_prop(context: &mut AuditSceneContext, target: &Gd<Node>, prop: String) {
    let props = context
        .animated_props
        .entry(target.instance_id())
        .or_default();
    if !props.contains(&prop) {
        props.push(prop);
    }
}

fn is_block_target(target: &Gd<Node>) -> bool {
    target.is_script_class("SKCloner") || target.is_script_class("SKEffector")
}

fn has_scene_ibl(scene: &Gd<Node>) -> Result<bool, ScriptValueError> {
    let Some(environment) = scene.read_property("environment").to_object() else {
        return Ok(false);
    };
    Ok(!environment
        .read_property("ibl_uid")
        .to_script_string()?
        .is_empty())
}

fn record_lsystem_modules(
    lsystem: &Gd<Node>,
    context: &mut AuditSceneContext,
) -> Result<(), ScriptValueError> {
    let modules = lsystem.read_property("modules").to_script_dictionary()?;
    for (_name, module_entry) in modules.iter_shared() {
        if module_entry.get_type() != VariantType::DICTIONARY {
            continue;
        }
        let module_entry = module_entry.to_script_dictionary()?;
        let datablock_uid = module_entry
            .resolve_entry("datablock", GString::new())
            .to_script_string()?;
        if !datablock_uid.is_empty() {
            context.lsystem_module_datablocks.insert(datablock_uid);
        }
    }
    Ok(())
}

fn record_scene_node(
    node: Gd<Node>,
    context: &mut AuditSceneContext,
    players: &mut Vec<Gd<AnimationPlayer>>,
) -> Result<(), ScriptValueError> {
    if node.is_script_class("SKMesh") {
        context.meshes.push(node);
    } else if node.is_script_class("SKCloner") {
        context.cloners.push(node.clone());
        for source in resolve_cloner_sources(&node)?.meshes {
            context.cloner_source_meshes.insert(source.instance_id());
        }
    } else if node.is_script_class("SKLight") {
        context.lights.push(node);
    } else if node.is_script_class("SKLSystem") {
        context.lsystems.push(node.clone());
        record_lsystem_modules(&node, context)?;
    } else if let Ok(player) = node.try_cast::<AnimationPlayer>() {
        players.push(player);
    }
    Ok(())
}

fn resolve_animated_block_prop(
    block: &Gd<Node>,
    track_path: &NodePath,
) -> Result<String, ScriptValueError> {
    if track_path.get_subname_count() == 0 {
        return Ok(String::new());
    }
    let head = track_path.get_subname(0).to_string();
    if is_node_transform_prop(&head) {
        return Ok(String::new());
    }
    let schema = block.call_script_method("param_schema", &[])?;
    let Some(schema) = schema.to_object() else {
        return Ok(head);
    };
    let index = schema.read_property("index").to_script_dictionary()?;
    let Some(entry) = index.get(&GString::from(&head).to_variant()) else {
        return Ok(head);
    };
    entry
        .to_script_dictionary()?
        .read_entry("path")?
        .to_script_string()
}

fn record_animation_track(
    animation_root: &Gd<Node>,
    animation: &Gd<Animation>,
    track: i32,
    context: &mut AuditSceneContext,
) -> Result<(), ScriptValueError> {
    if !animation.track_is_enabled(track) {
        return Ok(());
    }
    let track_path = animation.track_get_path(track);
    let names = track_path.to_variant().call("get_concatenated_names", &[]);
    let target_path = NodePath::from(&names.stringify());
    let Some(target) = animation_root.get_node_or_null(&target_path) else {
        return Ok(());
    };
    context.animated_nodes.insert(target.instance_id());
    if is_block_target(&target) {
        let prop = resolve_animated_block_prop(&target, &track_path)?;
        if !prop.is_empty() {
            record_animated_prop(context, &target, prop);
        }
    }
    Ok(())
}

fn record_player_tracks(
    scene: &Gd<Node>,
    player: &Gd<AnimationPlayer>,
    context: &mut AuditSceneContext,
) -> Result<(), ScriptValueError> {
    let animation_root = player
        .get_node_or_null(&player.get_root_node())
        .unwrap_or_else(|| scene.clone());
    for animation_name in player.get_animation_list().as_slice() {
        if *animation_name == "RESET" {
            continue;
        }
        let Some(animation) = player.get_animation(&StringName::from(animation_name)) else {
            continue;
        };
        for track in 0..animation.get_track_count() {
            record_animation_track(&animation_root, &animation, track, context)?;
        }
    }
    Ok(())
}

fn record_graph_node_ports(
    graph_node: &Gd<Object>,
    target: &Gd<Node>,
    context: &mut AuditSceneContext,
) -> Result<(), ScriptValueError> {
    let ports = graph_node.read_property("ports").to_script_array()?;
    for port in ports.iter_shared() {
        let prop = port.to_script_string()?;
        if !prop.is_empty() && !is_node_transform_prop(&prop) {
            record_animated_prop(context, target, prop);
        }
    }
    let links = graph_node.read_property("links").to_script_dictionary()?;
    for (port, link) in links.iter_shared() {
        if link.to_script_string()?.is_empty() {
            continue;
        }
        let prop = port.to_script_string()?;
        if !prop.is_empty() && !is_node_transform_prop(&prop) {
            record_animated_prop(context, target, prop);
        }
    }
    Ok(())
}

fn record_graph_node(
    scene: &Gd<Node>,
    graph_node: &Variant,
    context: &mut AuditSceneContext,
) -> Result<(), ScriptValueError> {
    let Some(graph_node) = graph_node.to_object() else {
        return Ok(());
    };
    let target_value = graph_node.read_property("target");
    let target_text = target_value.to_script_string()?;
    if target_text.is_empty() || target_text == "." {
        return Ok(());
    }
    let conversion = target_value.try_to::<NodePath>();
    let target_path = conversion.map_err(|_| ScriptValueError::Convert {
        expected: "NodePath",
        found: target_value.get_type(),
    })?;
    let Some(target) = scene.get_node_or_null(&target_path) else {
        return Ok(());
    };
    context.animated_nodes.insert(target.instance_id());
    let is_property_node = is_block_target(&target)
        && graph_node.read_property("type").compare_text("property")?
        && graph_node
            .read_property("target_resource")
            .compare_text("")?;
    if is_property_node {
        record_graph_node_ports(&graph_node, &target, context)?;
    }
    Ok(())
}

fn record_binding_targets(
    scene: &Gd<Node>,
    context: &mut AuditSceneContext,
) -> Result<(), ScriptValueError> {
    let Some(graph) = scene.read_property("bindings_graph").to_object() else {
        return Ok(());
    };
    let nodes = graph.read_property("nodes").to_script_array()?;
    for graph_node in nodes.iter_shared() {
        record_graph_node(scene, &graph_node, context)?;
    }
    Ok(())
}

pub(crate) fn collect_scene_context(
    scene: &Gd<Node>,
) -> Result<AuditSceneContext, ScriptValueError> {
    let mut context = build_empty_scene_context();
    context.has_scene = true;
    context.has_ibl = has_scene_ibl(scene)?;
    let mut stack = vec![scene.clone()];
    let mut players = Vec::new();
    while let Some(node) = stack.pop() {
        stack.extend(node.get_children().iter_shared());
        record_scene_node(node, &mut context, &mut players)?;
    }
    for player in &players {
        record_player_tracks(scene, player, &mut context)?;
    }
    record_binding_targets(scene, &mut context)?;
    Ok(context)
}
