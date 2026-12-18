use crate::api::BlockWarnings;
use crate::model::BlockNode;
use std::rc::Rc;

impl BlockNode {
    pub fn set_warnings(&mut self, source: Option<Rc<dyn BlockWarnings>>) {
        match self {
            Self::Mesh(mesh) => mesh.bind_mut().set_warnings(source),
            Self::Cloner(cloner) => cloner.bind_mut().set_warnings(source),
            Self::Light(light) => light.bind_mut().set_warnings(source),
            Self::LSystem(lsystem) => lsystem.bind_mut().set_warnings(source),
            Self::Field(_) | Self::Deformer(_) | Self::Effector(_) => {}
        }
    }
}
