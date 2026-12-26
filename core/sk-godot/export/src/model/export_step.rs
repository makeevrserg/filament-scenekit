#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ExportStep {
    pub(crate) key: &'static str,
    pub(crate) label: &'static str,
    pub(crate) kind: ExportStepKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ExportStepKind {
    Tool(ToolStep),
    FirstFrame,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ToolStep {
    DesktopShaders,
    MobileShaders,
    Pack,
}
