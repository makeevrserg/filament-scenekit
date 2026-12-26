use crate::object::AuditSummary;
use godot::builtin::VarDictionary;
use sk_godot_scriptvalue::util::insert_entry;

impl AuditSummary {
    pub(crate) fn to_dictionary(&self) -> VarDictionary {
        let mut summary = VarDictionary::new();
        insert_entry(&mut summary, "static_tris", self.static_tris);
        insert_entry(&mut summary, "cloner_tris", self.cloner_tris);
        insert_entry(&mut summary, "gpu_instances", self.gpu_instances);
        insert_entry(&mut summary, "cpu_instances", self.cpu_instances);
        insert_entry(&mut summary, "max_frag_octaves", self.max_frag_octaves);
        insert_entry(&mut summary, "light_count", self.light_count);
        insert_entry(&mut summary, "texture_count", self.texture_count);
        insert_entry(&mut summary, "est_astc_bytes", self.est_astc_bytes);
        insert_entry(&mut summary, "transparent_meshes", self.transparent_meshes);
        summary
    }
}
