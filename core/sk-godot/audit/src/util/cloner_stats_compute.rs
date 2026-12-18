use crate::model::{AuditSceneContext, ClonerStats};
use crate::util::{
    check_gpu_motion, collect_mesh_materials, estimate_mesh_tris, resolve_cloner_sources,
};
use godot::builtin::Vector3i;
use godot::classes::Node;
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VariantExt};
use std::ops::Div;

const MICRO_PARTICLE_RADIUS: f64 = 0.05;
const MICRO_PARTICLE_MAX_SEGMENTS: i64 = 6;
const LIT_MICRO_PARTICLE_RADIUS: f64 = 0.04;

fn count_cloner_instances(cloner: &Gd<Node>) -> Result<i64, ScriptValueError> {
    let mode = cloner.read_property("mode").to_script_string()?;
    match mode.as_str() {
        "radial" => {
            let radial = cloner.read_property("cloner/distribution/radial_count");
            Ok(radial.to_script_int()?.max(0))
        }
        "modules" => {
            let modules = cloner.read_property("cloner/distribution/modules_count");
            Ok(modules.to_script_int()?.max(0))
        }
        _ => {
            let grid = cloner.read_property("cloner/distribution/count");
            let Ok(grid) = grid.try_to::<Vector3i>() else {
                return Ok(1);
            };
            let columns = i64::from(grid.x).max(0);
            let rows = i64::from(grid.y).max(0);
            let layers = i64::from(grid.z).max(0);
            Ok(columns * rows * layers)
        }
    }
}

fn record_source_mesh(mesh: &Gd<Node>, stats: &mut ClonerStats) -> Result<(), ScriptValueError> {
    let mut is_lit_micro = false;
    let datablock = mesh.read_property("datablock");
    let sphere = datablock
        .to_object()
        .filter(|object| object.is_sk_class("SKSphere"));
    if let Some(sphere) = sphere {
        let radius = sphere.read_property("radius").to_script_float()?;
        let segments = sphere.read_property("segments").to_script_int()?;
        if radius <= MICRO_PARTICLE_RADIUS && segments > MICRO_PARTICLE_MAX_SEGMENTS {
            stats.has_overtessellated_micro_sphere = true;
            stats.max_micro_segments = stats.max_micro_segments.max(segments);
        }
        is_lit_micro = radius <= LIT_MICRO_PARTICLE_RADIUS;
    }
    for material in collect_mesh_materials(mesh)? {
        if is_lit_micro && material.read_property("materialType").compare_text("lit")? {
            stats.has_lit_micro_sphere = true;
        }
        if material.read_property("alphaMode").compare_text("blend")? {
            stats.has_blend_material = true;
        }
    }
    Ok(())
}

pub(crate) fn compute_cloner_stats(
    cloner: &Gd<Node>,
    context: &AuditSceneContext,
) -> Result<ClonerStats, ScriptValueError> {
    let count = count_cloner_instances(cloner)?;
    let motion = check_gpu_motion(cloner, count, context)?;
    let sources = resolve_cloner_sources(cloner)?;
    let slot_count = sources.slot_count.max(1);
    let mut stats = ClonerStats {
        count,
        avg_source_tris: 0,
        total_tris: 0,
        is_gpu_eligible: motion.is_eligible,
        is_static: motion.is_static,
        cpu_reason: motion.reason,
        has_overtessellated_micro_sphere: false,
        max_micro_segments: 0,
        has_lit_micro_sphere: false,
        has_blend_material: false,
    };
    let mut sum_tris = 0;
    for mesh in &sources.meshes {
        sum_tris += estimate_mesh_tris(mesh)?;
        record_source_mesh(mesh, &mut stats)?;
    }
    stats.avg_source_tris = (sum_tris as f64).div(slot_count as f64).round() as i64;
    stats.total_tris = count * stats.avg_source_tris;
    Ok(stats)
}
