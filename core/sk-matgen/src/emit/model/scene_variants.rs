#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SceneVariants {
    pub(crate) has_shadows: bool,
    pub(crate) has_vsm: bool,
    pub(crate) has_ssr: bool,
    pub(crate) has_fog: bool,
    pub(crate) has_motion_vectors: bool,
}
