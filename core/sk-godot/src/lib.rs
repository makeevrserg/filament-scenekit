pub(crate) mod godot {
    pub(crate) use sk_exporter::SkExporter;
    pub(crate) use sk_perf_audit::SkPerfAudit;
    pub(crate) use sk_timelines::SkTimelines;
    mod scene_kit_extension;
    mod sk_core;
    mod sk_exporter;
    mod sk_mat_shader;
    mod sk_perf_audit;
    mod sk_timelines;
}

pub(crate) mod model {
    pub(crate) use audit_scene_context::AuditSceneContext;
    pub(crate) use audit_summary::AuditSummary;
    pub(crate) use cloner_sources::ClonerSources;
    pub(crate) use cloner_stats::ClonerStats;
    pub(crate) use exporter_state::{ExportedNode, ExporterState};
    pub(crate) use finding_severity::FindingSeverity;
    pub(crate) use frame_snapshot::FrameSnapshot;
    pub(crate) use gpu_motion::GpuMotion;
    pub(crate) use manifest_scene_parts::ManifestSceneParts;
    pub(crate) use material_analysis::{MaterialAnalysis, OversizedTexture};
    pub(crate) use material_slot_expressions::MaterialSlotExpressions;
    pub(crate) use module_snapshot::ModuleSnapshot;
    pub(crate) use script_value_error::ScriptValueError;
    pub(crate) use shader_node_context::ShaderNodeContext;
    mod audit_scene_context;
    mod audit_summary;
    mod cloner_sources;
    mod cloner_stats;
    mod exporter_state;
    mod finding_severity;
    mod frame_snapshot;
    mod gpu_motion;
    mod manifest_scene_parts;
    mod material_analysis;
    mod material_slot_expressions;
    mod module_snapshot;
    mod script_value_error;
    mod shader_node_context;
}

pub(crate) mod util {
    pub(crate) use any_array_ext::AnyArrayExt;
    pub(crate) use any_dictionary_ext::AnyDictionaryExt;
    pub(crate) use buffer_convert::{
        build_mesh_dictionary, decode_le_floats, pack_multimesh_transforms,
    };
    pub(crate) use cloner_source_resolve::resolve_cloner_sources;
    pub(crate) use cloner_stats_compute::compute_cloner_stats;
    pub(crate) use global_script::{
        call_global_static, create_global_instance, find_global_script,
    };
    pub(crate) use gpu_motion_check::check_gpu_motion;
    pub(crate) use material_graph_analysis::analyze_material_graph;
    pub(crate) use mesh_material_collect::collect_mesh_materials;
    pub(crate) use mesh_triangle_estimate::{estimate_mesh_tris, estimate_sphere_verts};
    pub(crate) use object_ext::ObjectExt;
    pub(crate) use perf_finding::{build_finding, compare_findings};
    pub(crate) use scene_context_collect::{build_empty_scene_context, collect_scene_context};
    pub(crate) use script_text_format::format_script_text;
    pub(crate) use shader_source_format::{
        format_float_literal, format_identifier, format_vec3_literal, format_vec4_literal,
    };
    pub(crate) use var_array_ext::VarArrayExt;
    pub(crate) use var_dictionary_ext::VarDictionaryExt;
    pub(crate) use variant_convert::{
        build_bindings_dictionary, build_generators_array, build_layer_states_dictionary,
        build_properties_dictionary, build_value_variant, find_variant_action, insert_entry,
        resolve_duration,
    };
    pub(crate) use variant_ext::VariantExt;
    mod any_array_ext;
    mod any_dictionary_ext;
    mod audit_summary_ext;
    mod buffer_convert;
    mod cloner_source_resolve;
    mod cloner_stats_compute;
    mod exporter_state_ext;
    mod global_script;
    mod gpu_motion_check;
    mod material_graph_analysis;
    mod mesh_material_collect;
    mod mesh_triangle_estimate;
    mod object_ext;
    mod perf_finding;
    mod scene_context_collect;
    mod script_text_format;
    mod shader_source_format;
    mod var_array_ext;
    mod var_dictionary_ext;
    mod variant_convert;
    mod variant_ext;
}
