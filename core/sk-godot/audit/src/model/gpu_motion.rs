#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GpuMotion {
    pub(crate) is_eligible: bool,
    pub(crate) is_static: bool,
    pub(crate) reason: String,
}
