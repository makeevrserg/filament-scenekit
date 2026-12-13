use crate::frame::model::FrameLookup;
use sk_core::scene::model::Scene;

pub(crate) struct GeneratorWriteContext<'a> {
    pub(crate) scene: &'a Scene,
    pub(crate) lookup: &'a FrameLookup,
    pub(crate) module_colors: bool,
    pub(crate) skips_unevaluated: bool,
}
