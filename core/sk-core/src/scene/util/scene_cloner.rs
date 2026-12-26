use crate::cloner::util::write_selection;
use crate::curl::util::build_seeded_curl_cache;
use crate::effector::model::EffectorCache;
use crate::effector::util::{apply_effector, build_empty_effector_cache};
use crate::manifest::model::ClonerDef;
use crate::math::model::Mat4;
use crate::math::util::{build_mat4_from_trs, build_quat_from_euler_xyz_degrees};
use crate::motion::model::{ModuleSlot, MotionInput};
use crate::motion::util::{
    build_empty_motion_state, try_update_motion_uniforms, update_motion_output,
};
use crate::scene::model::{
    ClonerScratch, ClonerTarget, Context, CurlSlotKey, GeneratorOutput, Instance, MeshTraversal,
    SourceMesh,
};
use crate::scene::util::{
    build_empty_module_output, collect_ancestors, compute_local_matrix, replace_text,
};
use rayon::prelude::{IntoParallelRefIterator as _, ParallelIterator as _};
use std::collections::HashMap;

const PARALLEL_THRESHOLD: usize = 2048;

fn build_seeded_effector_cache(
    ctx: &Context<'_>,
    key: CurlSlotKey,
    instances: &[Instance],
) -> EffectorCache {
    EffectorCache {
        curl: build_seeded_curl_cache(ctx.baked_curls.get(&key), instances),
        ..build_empty_effector_cache()
    }
}

fn collect_source_meshes<'a>(
    ctx: &Context<'a>,
    cloner: usize,
    source: usize,
) -> Vec<SourceMesh<'a>> {
    let manifest = ctx.manifest;
    let cloner_line = collect_ancestors(ctx.index, cloner);
    let mut frame = Mat4::IDENTITY;
    for node in collect_ancestors(ctx.index, source)
        .into_iter()
        .take_while(|ancestor| !cloner_line.contains(ancestor))
    {
        frame = compute_local_matrix(&manifest.nodes[node]) * frame;
    }
    frame.0[12..15].fill(0.0);
    let mut out = Vec::new();
    let mut stack = vec![MeshTraversal {
        node: source,
        matrix: frame,
    }];
    while let Some(entry) = stack.pop() {
        let node = &manifest.nodes[entry.node];
        match node.datablock.as_deref() {
            Some(datablock) => out.push(SourceMesh {
                datablock,
                orientation: entry.matrix,
            }),
            None if node.kind == "group" || entry.node == source => {
                for &child in node
                    .children
                    .iter()
                    .rev()
                    .filter(|&&child_index| child_index < manifest.nodes.len())
                {
                    let matrix = entry.matrix * compute_local_matrix(&manifest.nodes[child]);
                    stack.push(MeshTraversal {
                        node: child,
                        matrix,
                    });
                }
            }
            None => {}
        }
    }
    out
}

fn prepare_cloner_slots<'a>(
    ctx: &Context<'a>,
    node_index: usize,
    def: &ClonerDef,
    output: &mut GeneratorOutput,
) -> Vec<Vec<ModuleSlot>> {
    let slot_meshes: Vec<Vec<SourceMesh<'a>>> = def
        .sources
        .iter()
        .map(|uid| {
            ctx.find_node_index(uid)
                .map(|source| collect_source_meshes(ctx, node_index, source))
                .unwrap_or_default()
        })
        .collect();
    let mut symbols: Vec<&str> = slot_meshes
        .iter()
        .flatten()
        .map(|mesh| mesh.datablock)
        .collect();
    symbols.sort_unstable();
    symbols.dedup();
    output
        .modules
        .resize_with(symbols.len(), build_empty_module_output);
    for (module, &symbol) in output.modules.iter_mut().zip(&symbols) {
        replace_text(&mut module.symbol, symbol);
        replace_text(&mut module.datablock, symbol);
        module.transforms.clear();
        module.scale_slot = None;
    }
    slot_meshes
        .iter()
        .map(|meshes| {
            meshes
                .iter()
                .filter_map(|mesh| {
                    let module = symbols.binary_search(&mesh.datablock).ok()?;
                    Some(ModuleSlot {
                        module,
                        orientation: mesh.orientation,
                    })
                })
                .collect()
        })
        .collect()
}

fn apply_cloner_effectors(
    ctx: &Context<'_>,
    node_index: usize,
    def: &ClonerDef,
    cloner_world: &Mat4,
    instances: &mut [Instance],
    curl_paths: &mut HashMap<CurlSlotKey, EffectorCache>,
) {
    for (slot, reference) in def.effectors.iter().enumerate() {
        if !reference.enabled {
            continue;
        }
        let Some(effector_node) = ctx.find_node_index(&reference.node) else {
            continue;
        };
        let Some(effector) = ctx.manifest.nodes[effector_node]
            .effector
            .as_deref()
            .and_then(|id| ctx.find_effector(id))
        else {
            continue;
        };
        let key = CurlSlotKey {
            node: node_index,
            slot: Some(slot),
        };
        let cache = curl_paths
            .entry(key)
            .or_insert_with(|| build_seeded_effector_cache(ctx, key, instances));
        apply_effector(ctx, effector, cloner_world, instances, cache, slot);
    }
}

fn build_instance_mat4(instance: &Instance) -> Mat4 {
    let rotation = build_quat_from_euler_xyz_degrees(instance.euler) * instance.rotation;
    build_mat4_from_trs(instance.position, rotation, instance.scale)
}

fn write_cloner_transforms(
    ctx: &Context<'_>,
    instances: &[Instance],
    selection: &[usize],
    slots: &[Vec<ModuleSlot>],
    output: &mut GeneratorOutput,
) {
    let estimate = instances.len() / output.modules.len().max(1);
    for module in &mut output.modules {
        module.transforms.reserve(estimate);
    }
    if ctx.workers.count() >= 2 && instances.len() >= PARALLEL_THRESHOLD {
        let clones: Vec<Mat4> = ctx
            .workers
            .run(|| instances.par_iter().map(build_instance_mat4).collect());
        for (clone, &slot) in clones.into_iter().zip(selection.iter()) {
            for slot_entry in slots.get(slot).into_iter().flatten() {
                let transform = (clone * slot_entry.orientation).0;
                output.modules[slot_entry.module].transforms.push(transform);
            }
        }
    } else {
        for (instance, &slot) in instances.iter().zip(selection.iter()) {
            let clone = build_instance_mat4(instance);
            for slot_entry in slots.get(slot).into_iter().flatten() {
                let transform = (clone * slot_entry.orientation).0;
                output.modules[slot_entry.module].transforms.push(transform);
            }
        }
    }
}

pub(crate) fn try_update_cloner_motion_fast(
    ctx: &Context<'_>,
    target: &ClonerTarget<'_>,
    id: &str,
    def: &ClonerDef,
    scratch: &ClonerScratch,
    curl_paths: &HashMap<CurlSlotKey, EffectorCache>,
    output: &mut GeneratorOutput,
) -> bool {
    let Some(program) = target.motion else {
        return false;
    };
    let node_index = target.node;
    let Some(state) = scratch.motion.get(&node_index) else {
        return false;
    };
    let key = CurlSlotKey {
        node: node_index,
        slot: program.select_curl_slot(),
    };
    let Some(caches) = curl_paths.get(&key) else {
        return false;
    };
    let slots = prepare_cloner_slots(ctx, node_index, def, output);
    let cloner_world = ctx.worlds[node_index];
    let input = MotionInput {
        program,
        cloner: def,
        cloner_world: &cloner_world,
        instances: &[],
        selection: &[],
        slots: &slots,
    };
    if !try_update_motion_uniforms(ctx, &input, caches, state, &mut output.modules) {
        return false;
    }
    replace_text(&mut output.id, id);
    replace_text(&mut output.node, &ctx.manifest.nodes[node_index].uid);
    true
}

pub(crate) fn update_cloner_output(
    ctx: &Context<'_>,
    target: ClonerTarget<'_>,
    id: &str,
    def: &ClonerDef,
    scratch: &mut ClonerScratch,
    curl_paths: &mut HashMap<CurlSlotKey, EffectorCache>,
    output: &mut GeneratorOutput,
) {
    let node_index = target.node;
    let slots = prepare_cloner_slots(ctx, node_index, def, output);
    let ClonerScratch {
        layout,
        instances,
        selection,
        motion,
    } = scratch;
    instances.clear();
    instances.extend(
        layout
            .iter()
            .enumerate()
            .map(|(index, transform)| Instance {
                index,
                euler: [0.0; 3],
                rest: transform.position,
                position: transform.position,
                rotation: transform.rotation,
                scale: transform.scale,
            }),
    );
    write_selection(def, instances.len(), selection);
    let cloner_world = ctx.worlds[node_index];
    if let Some(program) = target.motion {
        let input = MotionInput {
            program,
            cloner: def,
            cloner_world: &cloner_world,
            instances,
            selection,
            slots: &slots,
        };
        let key = CurlSlotKey {
            node: node_index,
            slot: program.select_curl_slot(),
        };
        let caches = curl_paths
            .entry(key)
            .or_insert_with(|| build_seeded_effector_cache(ctx, key, instances));
        let state = motion
            .entry(node_index)
            .or_insert_with(build_empty_motion_state);
        update_motion_output(ctx, &input, caches, state, &mut output.modules);
    } else {
        for module in &mut output.modules {
            module.motion = None;
        }
        apply_cloner_effectors(ctx, node_index, def, &cloner_world, instances, curl_paths);
        write_cloner_transforms(ctx, instances, selection, &slots, output);
    }
    replace_text(&mut output.id, id);
    replace_text(&mut output.node, &ctx.manifest.nodes[node_index].uid);
}
