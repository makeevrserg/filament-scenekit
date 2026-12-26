use crate::node::SkScene;
use godot::builtin::{GString, Variant};
use godot::classes::Object;
use godot::meta::ToGodot;
use godot::obj::Gd;
use sk_godot_hud::api::HudScene;
use sk_godot_hud::model::BindingInfo;
use sk_godot_hud::util::collect_binding_infos;
use sk_godot_preview::object::SkPreview;

pub(crate) struct HudSceneView {
    pub(crate) scene: Gd<SkScene>,
}

impl HudScene for HudSceneView {
    fn preview(&self) -> Option<Gd<SkPreview>> {
        let preview = self.scene.bind().preview.clone()?;
        preview.try_cast::<SkPreview>().ok()
    }

    fn is_playing(&self) -> bool {
        self.scene.bind().playing
    }

    fn speed(&self) -> f64 {
        self.scene.bind().preview_speed
    }

    fn renderer(&self) -> String {
        self.scene.bind().preview_renderer.to_string()
    }

    fn renderer_status(&self) -> String {
        self.scene.bind().renderer_status.to_string()
    }

    fn bindings(&self) -> Vec<BindingInfo> {
        let bindings = self.scene.bind().bindings.clone();
        collect_binding_infos(
            bindings
                .iter_shared()
                .flatten()
                .map(Gd::upcast::<Object>),
        )
    }

    fn preview_value(&self, id: &str, default: Variant) -> Variant {
        self.scene
            .bind()
            .preview_values
            .get(&GString::from(id).to_variant())
            .unwrap_or(default)
    }
}
