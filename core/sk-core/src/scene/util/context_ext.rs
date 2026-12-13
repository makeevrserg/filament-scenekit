use crate::manifest::model::{Effector, Field};
use crate::scene::model::Context;

impl<'a> Context<'a> {
    pub(crate) fn find_node_index(&self, uid: &str) -> Option<usize> {
        self.index.nodes.get(uid).copied()
    }

    pub(crate) fn find_field(&self, id: &str) -> Option<&'a Field> {
        self.index
            .fields
            .get(id)
            .map(|&field_index| &self.manifest.fields[field_index])
    }

    pub(crate) fn find_effector(&self, id: &str) -> Option<&'a Effector> {
        self.index
            .effectors
            .get(id)
            .map(|&effector_index| &self.manifest.effectors[effector_index])
    }
}
