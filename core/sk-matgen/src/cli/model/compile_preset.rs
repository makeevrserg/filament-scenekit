#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum CompilePreset {
    Desktop,
    DesktopMobile,
    Ios,
    Android,
    Validate,
}
