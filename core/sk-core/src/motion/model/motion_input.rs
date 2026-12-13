use crate::manifest::model::ClonerDef;
use crate::math::model::Mat4;
use crate::motion::model::{ModuleSlot, MotionProgram};
use crate::scene::model::Instance;

pub(crate) struct MotionInput<'a> {
    pub(crate) program: &'a MotionProgram,
    pub(crate) cloner: &'a ClonerDef,
    pub(crate) cloner_world: &'a Mat4,
    pub(crate) instances: &'a [Instance],
    pub(crate) selection: &'a [usize],
    pub(crate) slots: &'a [Vec<ModuleSlot>],
}
