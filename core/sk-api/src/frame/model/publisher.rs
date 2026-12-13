use crate::frame::model::{DeformerTrack, FrameLookup, LSystemTrack, ModuleTrack};
use crate::v1::Frame;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Publisher {
    pub(crate) lookup: FrameLookup,
    pub(crate) frame: Frame,
    pub(crate) data: Vec<u8>,
    pub(crate) spare: Vec<u8>,
    pub(crate) layout: Vec<usize>,
    pub(crate) next_layout: Vec<usize>,
    pub(crate) modules: Vec<Vec<ModuleTrack>>,
    pub(crate) lsystems: Vec<LSystemTrack>,
    pub(crate) deformers: Vec<DeformerTrack>,
    pub(crate) is_published: bool,
    pub(crate) is_scene_replaced: bool,
}
