#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct AuditSummary {
    pub(crate) static_tris: i64,
    pub(crate) cloner_tris: i64,
    pub(crate) gpu_instances: i64,
    pub(crate) cpu_instances: i64,
    pub(crate) max_frag_octaves: i64,
    pub(crate) light_count: i64,
    pub(crate) texture_count: i64,
    pub(crate) est_astc_bytes: i64,
}
