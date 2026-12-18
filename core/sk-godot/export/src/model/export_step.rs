#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ExportStep {
    pub(crate) key: &'static str,
    pub(crate) label: &'static str,
    pub(crate) kind: ExportStepKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ExportStepKind {
    DesktopShaders,
    MobileShaders,
    Pack,
}
