use godot::builtin::PackedStringArray;
use godot::classes::Node;
use godot::obj::Gd;
use sk_godot_audit::object::SkPerfAudit;
use sk_godot_block::api::BlockWarnings;

pub(crate) struct LooseBlockWarnings;

impl BlockWarnings for LooseBlockWarnings {
    fn warnings(&self, block: &Gd<Node>) -> PackedStringArray {
        SkPerfAudit::format_node_warnings(SkPerfAudit::audit_block(block, None).upcast_any_array())
    }
}
