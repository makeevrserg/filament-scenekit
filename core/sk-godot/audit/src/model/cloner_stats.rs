#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ClonerStats {
    pub(crate) count: i64,
    pub(crate) avg_source_tris: i64,
    pub(crate) total_tris: i64,
    pub(crate) is_gpu_eligible: bool,
    pub(crate) is_static: bool,
    pub(crate) cpu_reason: String,
    pub(crate) has_overtessellated_micro_sphere: bool,
    pub(crate) max_micro_segments: i64,
    pub(crate) has_lit_micro_sphere: bool,
    pub(crate) has_blend_material: bool,
}
