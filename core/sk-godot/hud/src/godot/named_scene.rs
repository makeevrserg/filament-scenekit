use crate::api::HudScene;
use crate::model::BindingInfo;
use crate::util::{collect_bindings, read_preview_value};
use godot::builtin::{GString, Variant};
use godot::classes::Node3D;
use godot::obj::Gd;
use sk_godot_preview::object::SkPreview;

pub(crate) struct NamedScene {
    pub(crate) node: Gd<Node3D>,
}

impl NamedScene {
    fn read_text(&self, property: &str) -> String {
        let text = self.node.get(property).try_to_relaxed::<GString>();
        text.unwrap_or_default().to_string()
    }

    fn read_renderer_text(&self, property: &str) -> String {
        if !self.node.has_signal("renderer_status_changed") {
            return String::new();
        }
        self.read_text(property)
    }
}

impl HudScene for NamedScene {
    fn preview(&self) -> Option<Gd<SkPreview>> {
        let mut scene = self.node.clone();
        scene.call("preview", &[]).try_to::<Gd<SkPreview>>().ok()
    }

    fn is_playing(&self) -> bool {
        self.node.get("playing").booleanize()
    }

    fn speed(&self) -> f64 {
        self.node
            .get("preview_speed")
            .try_to_relaxed::<f64>()
            .unwrap_or(1.0)
    }

    fn renderer(&self) -> String {
        self.read_renderer_text("preview_renderer")
    }

    fn renderer_status(&self) -> String {
        self.read_renderer_text("renderer_status")
    }

    fn bindings(&self) -> Vec<BindingInfo> {
        collect_bindings(&self.node)
    }

    fn preview_value(&self, id: &str, default: Variant) -> Variant {
        read_preview_value(&self.node, id, default)
    }
}
