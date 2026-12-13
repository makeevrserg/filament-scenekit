#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Uses {
    pub(crate) dynamic: bool,
    pub(crate) params: bool,
    pub(crate) random: bool,
}
