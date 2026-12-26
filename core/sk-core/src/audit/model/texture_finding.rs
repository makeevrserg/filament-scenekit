#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GradientAxis {
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureFinding {
    SolidColor {
        width: u32,
        height: u32,
    },
    Gradient1D {
        width: u32,
        height: u32,
        axis: GradientAxis,
        suggested_width: u32,
        suggested_height: u32,
        savings_factor: u32,
    },
    LowDetailOversized {
        width: u32,
        height: u32,
        unique_colors: usize,
        suggested_width: u32,
        suggested_height: u32,
    },
    OpaqueAlpha {
        width: u32,
        height: u32,
    },
}
