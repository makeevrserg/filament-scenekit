pub mod model {
    pub(crate) use audit_scene_context::AuditSceneContext;
    pub use audited_scene::AuditedScene;
    pub(crate) use cloner_sources::ClonerSources;
    pub(crate) use cloner_stats::ClonerStats;
    pub(crate) use finding_severity::FindingSeverity;
    pub(crate) use gpu_motion::GpuMotion;
    pub(crate) use material_analysis::{MaterialAnalysis, OversizedTexture, TextureAuditEntry};
    mod audit_scene_context;
    mod audited_scene;
    mod cloner_sources;
    mod cloner_stats;
    mod finding_severity;
    mod gpu_motion;
    mod material_analysis;
}

pub mod object {
    pub(crate) use sk_perf_audit::AuditSummary;
    pub use sk_perf_audit::SkPerfAudit;
    mod sk_perf_audit;
}

pub(crate) mod util {
    pub(crate) use audit_text_format::{format_summary_text, format_warning_text};
    pub(crate) use audited_scene_read::read_audited_scene;
    pub(crate) use cloner_source_resolve::resolve_cloner_sources;
    pub(crate) use cloner_stats_compute::compute_cloner_stats;
    pub(crate) use deformer_child_check::has_child_deformer;
    pub(crate) use gpu_motion_check::check_gpu_motion;
    pub(crate) use instanced_source_mesh_read::read_instanced_source_mesh;
    pub(crate) use material_graph_analysis::analyze_material_graph;
    pub(crate) use material_label_resolve::resolve_material_label;
    pub(crate) use mesh_material_collect::collect_mesh_materials;
    pub(crate) use mesh_triangle_estimate::{estimate_mesh_tris, estimate_sphere_verts};
    pub(crate) use perf_finding::{build_finding, compare_findings};
    pub(crate) use render_toggle_build::build_render_toggle;
    pub(crate) use scene_context_collect::{build_empty_scene_context, collect_scene_context};
    mod audit_summary_ext;
    mod audit_text_format;
    mod audited_scene_read;
    mod cloner_source_resolve;
    mod cloner_stats_compute;
    mod deformer_child_check;
    mod gpu_motion_check;
    mod instanced_source_mesh_read;
    mod material_graph_analysis;
    mod material_label_resolve;
    mod mesh_material_collect;
    mod mesh_triangle_estimate;
    mod perf_finding;
    mod render_toggle_build;
    mod scene_context_collect;
}
