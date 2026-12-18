#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompilePreset {
    Desktop,
    DesktopMobile,
    Ios,
    Android,
    Validate,
}
