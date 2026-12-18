use crate::node::SkScene;
use godot::builtin::PackedStringArray;
use godot::classes::Node;
use godot::obj::Gd;
use sk_godot_audit::object::SkPerfAudit;
use sk_godot_block::api::BlockWarnings;

pub(crate) struct SceneBlockWarnings {
    pub(crate) scene: Gd<SkScene>,
}

impl BlockWarnings for SceneBlockWarnings {
    fn warnings(&self, block: &Gd<Node>) -> PackedStringArray {
        let cached = self.scene.bind().cached_findings(block);
        let findings = cached.unwrap_or_else(|| {
            SkPerfAudit::audit_block(block, Some(self.scene.clone().upcast::<Node>())).upcast_any_array()
        });
        SkPerfAudit::format_node_warnings(findings)
    }
}
