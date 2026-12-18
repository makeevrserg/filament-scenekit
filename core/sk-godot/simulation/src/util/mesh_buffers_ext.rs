use crate::util::{build_mesh_indices, build_vector2_array, build_vector3_array};
use godot::builtin::VarDictionary;
use sk_core::procedural::model::MeshBuffers;
use sk_godot_scriptvalue::util::insert_entry;

pub(crate) trait MeshBuffersExt {
    fn to_dictionary(&self) -> VarDictionary;
}

impl MeshBuffersExt for MeshBuffers {
    fn to_dictionary(&self) -> VarDictionary {
        let mut out = VarDictionary::new();
        insert_entry(&mut out, "positions", build_vector3_array(&self.positions));
        insert_entry(&mut out, "normals", build_vector3_array(&self.normals));
        insert_entry(&mut out, "uvs", build_vector2_array(&self.uvs));
        insert_entry(&mut out, "indices", build_mesh_indices(&self.indices));
        out
    }
}
