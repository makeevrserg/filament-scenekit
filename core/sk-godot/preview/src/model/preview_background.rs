use godot::builtin::Color;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PreviewBackground {
    pub(crate) color: Color,
    pub(crate) has_ibl: bool,
}
