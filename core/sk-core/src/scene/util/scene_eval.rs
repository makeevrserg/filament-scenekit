use crate::cloner::util::write_layout;
use crate::graph::model::GraphInputs;
use crate::graph::util::{is_graph_empty, run_graph_post, run_graph_pre};
use crate::lsystem::util::{update_system_output, write_module_layout};
use crate::manifest::model::{ClonerDef, Distribution, Manifest};
use crate::math::model::Mat4;
use crate::scene::model::{
    AnimatedObject, ClonerTarget, Context, Dirty, GeneratorKind, GeneratorPlan, ObjectKind, Plan,
    Prepared, Scene,
};
use crate::scene::util::{
    build_empty_generator_output, compute_node_visibility, compute_node_worlds,
    try_update_cloner_motion_fast, update_cloner_output, update_procedural_scale,
};
use crate::statemachine::util::{apply_machine_pose, step_machine, take_machine_resets};
use crate::timeline::util::{apply_channel_value, apply_euler_rotations};
use crate::value::model::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

fn detect_scene_changes(scene: &mut Scene, plan: &Plan, first: bool) {
    scene.changed.clear();
    if first {
        scene.changed.resize(scene.values.len(), true);
    } else {
        scene.changed.extend(
            scene
                .values
                .iter()
                .zip(&scene.previous)
                .map(|(now, before)| now != before),
        );
    }
    scene.object_dirty.clear();
    scene.object_dirty.resize(plan.objects.len(), false);
    for (channel, &changed) in scene.changed.iter().enumerate() {
        if changed && let Some(object) = plan.channel_objects[channel] {
            scene.object_dirty[object] = true;
        }
    }
}

fn reset_animated_object(
    manifest: &mut Manifest,
    base: &Manifest,
    dirty: &mut Dirty,
    object: &AnimatedObject,
) {
    match object.kind {
        ObjectKind::Node => {
            dirty.nodes = true;
            for &node_index in &object.targets {
                let source = &base.nodes[node_index];
                let node = &mut manifest.nodes[node_index];
                node.translation = source.translation;
                node.rotation = source.rotation;
                node.scale = source.scale;
                node.visible = source.visible;
                dirty.locals[node_index] = true;
            }
        }
        ObjectKind::Effector => {
            for &effector_index in &object.targets {
                manifest.effectors[effector_index].clone_from(&base.effectors[effector_index]);
                dirty.effectors[effector_index] = true;
            }
        }
        ObjectKind::Field => {
            for &field_index in &object.targets {
                manifest.fields[field_index].clone_from(&base.fields[field_index]);
                dirty.fields[field_index] = true;
            }
        }
        ObjectKind::Generator => {
            for &generator_index in &object.targets {
                manifest.generators[generator_index].clone_from(&base.generators[generator_index]);
                dirty.generators[generator_index] = true;
            }
        }
    }
}

fn apply_scene_changes(scene: &mut Scene, prepared: &Prepared) {
    scene.dirty.clear();
    let base = &prepared.manifest;
    let mut euler = HashMap::new();
    for (slot, object) in prepared.plan.objects.iter().enumerate() {
        if !scene.object_dirty[slot] {
            continue;
        }
        reset_animated_object(&mut scene.manifest, base, &mut scene.dirty, object);
        for &channel in &object.channels {
            let Some(value) = &scene.values[channel] else {
                continue;
            };
            let key = &prepared.channels.keys[channel];
            apply_channel_value(
                &mut scene.manifest,
                &key.target,
                &key.property,
                value,
                &mut euler,
                &prepared.index.nodes,
            );
        }
    }
    apply_euler_rotations(&mut scene.manifest, euler);
}

fn update_datablock_scales(scene: &mut Scene) {
    for entry in &mut scene.datablock_scales {
        entry.scale = [1.0; 3];
    }
    for link in &scene.datablock_channels {
        let Some(value) = scene.values[link.channel].as_ref() else {
            continue;
        };
        let number = match value {
            Value::Text(_) => continue,
            Value::Vector(components) => match components.first() {
                Some(first) => *first,
                None => continue,
            },
            other => other.to_number(),
        };
        let Some(procedural) = scene.prepared.manifest.datablocks[link.datablock]
            .procedural
            .as_ref()
        else {
            continue;
        };
        let property = &scene.prepared.channels.keys[link.channel].property;
        update_procedural_scale(
            procedural,
            property,
            number as f32,
            &mut scene.datablock_scales[link.scale].scale,
        );
    }
}

fn prepare_cloner_layout(
    manifest: &Manifest,
    worlds: &[Mat4],
    lsystems: &std::collections::HashMap<String, crate::lsystem::model::LSystem>,
    layout: &mut Vec<crate::math::model::Transform>,
    generator_node: usize,
    cloner: &ClonerDef,
) {
    layout.clear();
    match &cloner.distribution {
        Distribution::Modules(modules) => {
            let host = manifest
                .nodes
                .iter()
                .position(|node| node.generator.as_deref() == Some(modules.generator.as_str()));
            let host_world = host.map_or(Mat4::IDENTITY, |host_index| worlds[host_index]);
            let to_cloner = worlds[generator_node].invert_affine() * host_world;
            write_module_layout(modules, lsystems, &to_cloner, layout);
        }
        other => write_layout(other, layout),
    }
}

fn resolve_cloner_motion<'a>(
    scene: &Scene,
    generator: &'a GeneratorPlan,
) -> Option<&'a crate::motion::model::MotionProgram> {
    generator.motion.as_ref().filter(|program| {
        program
            .datablocks
            .iter()
            .all(|datablock| scene.motion_datablocks.contains(datablock))
    })
}

fn evaluate_cloner_generator(
    scene: &mut Scene,
    prepared: &Prepared,
    slot: usize,
    generator: &GeneratorPlan,
) -> bool {
    let def = &scene.manifest.generators[generator.generator];
    let Some(cloner) = def.cloner.as_ref() else {
        return false;
    };
    let target = ClonerTarget {
        node: generator.node,
        motion: resolve_cloner_motion(scene, generator),
    };
    let fast_ctx = Context {
        manifest: &scene.manifest,
        index: &prepared.index,
        worlds: &scene.worlds,
        noise: &scene.noise,
        workers: &prepared.workers,
        time: scene.time,
        baked_curls: &prepared.baked_curls,
    };
    if try_update_cloner_motion_fast(
        &fast_ctx,
        &target,
        &def.id,
        cloner,
        &scene.cloner_scratch,
        &scene.curl_paths,
        &mut scene.generators[slot],
    ) {
        return true;
    }
    prepare_cloner_layout(
        &scene.manifest,
        &scene.worlds,
        &scene.lsystems,
        &mut scene.cloner_scratch.layout,
        generator.node,
        cloner,
    );
    let ctx = Context {
        manifest: &scene.manifest,
        index: &prepared.index,
        worlds: &scene.worlds,
        noise: &scene.noise,
        workers: &prepared.workers,
        time: scene.time,
        baked_curls: &prepared.baked_curls,
    };
    update_cloner_output(
        &ctx,
        target,
        &def.id,
        cloner,
        &mut scene.cloner_scratch,
        &mut scene.curl_paths,
        &mut scene.generators[slot],
    );
    true
}

fn evaluate_single_generator(
    scene: &mut Scene,
    prepared: &Prepared,
    slot: usize,
    generator: &GeneratorPlan,
) -> bool {
    let is_output_changed = match generator.kind {
        GeneratorKind::Lsystem => {
            let def = &scene.manifest.generators[generator.generator];
            let node = &scene.manifest.nodes[generator.node].uid;
            let output = &mut scene.generators[slot];
            update_system_output(
                def,
                node,
                &mut scene.lsystems,
                scene.time.as_secs_f64(),
                output,
            )
        }
        GeneratorKind::Cloner => evaluate_cloner_generator(scene, prepared, slot, generator),
    };
    if !is_output_changed {
        return false;
    }
    let output = &mut scene.generators[slot];
    output.revision += 1;
    for module in &mut output.modules {
        module.scale_slot = scene
            .datablock_scales
            .iter()
            .position(|entry| entry.datablock == module.datablock);
    }
    true
}

pub(crate) fn evaluate_scene_generators(scene: &mut Scene, prepared: &Prepared, first: bool) {
    let plan = &prepared.plan;
    scene
        .generators
        .resize_with(plan.generators.len(), build_empty_generator_output);
    let mut any_lsystem_changed = false;
    for (slot, generator) in plan.generators.iter().enumerate() {
        let is_motion_refresh = scene.is_motion_refresh && generator.motion.is_some();
        let is_lsystem_stale = generator.uses_lsystem && any_lsystem_changed;
        if !first && !generator.is_stale(&scene.dirty) && !is_motion_refresh && !is_lsystem_stale {
            continue;
        }
        let changed = evaluate_single_generator(scene, prepared, slot, generator);
        if matches!(generator.kind, GeneratorKind::Lsystem) && changed {
            any_lsystem_changed = true;
        }
    }
}

pub(crate) fn step_scene(scene: &mut Scene, apply_inputs: bool, machine_dt: Option<Duration>) {
    let dt_ms = machine_dt.map_or(0.0, |dt| dt.as_secs_f64() * 1000.0);
    scene.bindings.begin_step(apply_inputs);
    if !is_graph_empty(&scene.graph) {
        let mut io = GraphInputs {
            bindings: &mut scene.bindings,
            dt_ms,
            values: &scene.doc,
            base: &scene.prepared.base_values,
        };
        run_graph_pre(&mut scene.graph, &mut io);
    }
    if let Some(dt) = machine_dt {
        step_machine(
            &mut scene.machine,
            dt,
            &mut scene.bindings,
            &mut scene.events,
        );
    }
    scene.bindings.end_step();
}

pub(crate) fn evaluate_scene(scene: &mut Scene) {
    let prepared = Arc::clone(&scene.prepared);
    let first = !scene.primed;
    for reset in take_machine_resets(&mut scene.machine) {
        scene.rest[reset.channel] = Some(reset.value);
    }
    scene.doc.clone_from(&scene.rest);
    apply_machine_pose(&scene.machine, &scene.bindings, &mut scene.doc);
    std::mem::swap(&mut scene.values, &mut scene.previous);
    scene.values.clone_from(&scene.doc);
    if !is_graph_empty(&scene.graph) {
        let mut io = GraphInputs {
            bindings: &mut scene.bindings,
            dt_ms: 0.0,
            values: &scene.doc,
            base: &prepared.base_values,
        };
        for write in run_graph_post(&mut scene.graph, &mut io) {
            scene.values[write.channel] = Some(write.value);
        }
    }
    detect_scene_changes(scene, &prepared.plan, first);
    apply_scene_changes(scene, &prepared);
    if first || scene.dirty.nodes {
        compute_node_worlds(&scene.manifest, &prepared.index, &mut scene.worlds);
        compute_node_visibility(&scene.manifest, &prepared.index, &mut scene.node_visible);
    }
    let scale_dirty = scene
        .datablock_channels
        .iter()
        .any(|link| scene.changed[link.channel]);
    if first || scale_dirty {
        update_datablock_scales(scene);
    }
    evaluate_scene_generators(scene, &prepared, first);
    scene.primed = true;
}
