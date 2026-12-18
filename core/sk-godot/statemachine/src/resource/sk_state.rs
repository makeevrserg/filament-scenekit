use crate::resource::SkAction;
use crate::util::collect_item_manifests;
use godot::builtin::{Array, GString, VarDictionary, Variant, vdict};
use godot::classes::Resource;
use godot::meta::ToGodot;
use godot::obj::{Base, Gd};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::{build_name_uuid, format_id_safe};

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKState)]
pub struct SkState {
    base: Base<Resource>,
    #[export]
    id: GString,
    #[export]
    title: GString,
    #[export]
    clip: GString,
    #[export(range = (-10.0, 10.0, 0.001, or_greater, or_less))]
    #[init(val = 1.0)]
    speed: f64,
    #[export]
    #[var(hint = ENUM, hint_string = "loop,oneShot,pingPong")]
    #[init(val = GString::from("loop"))]
    loop_mode: GString,
    #[export]
    time_source: GString,
    #[export]
    on_enter: Array<Option<Gd<SkAction>>>,
}

impl SkState {
    pub(crate) fn read_id(&self) -> GString {
        self.id.clone()
    }

    fn resolve_clip_ref(&self, clip_ids: &VarDictionary) -> Variant {
        let fallback = GString::from(&format_id_safe(&self.clip.to_string())).to_variant();
        clip_ids.get(&self.clip.to_variant()).unwrap_or(fallback)
    }
}

#[godot_api]
impl SkState {
    #[func]
    fn manifest(&self, layer_id: GString, clip_ids: VarDictionary) -> VarDictionary {
        let id = self.id.to_string();
        let name = if self.title.is_empty() {
            &self.id
        } else {
            &self.title
        };
        let mut out = vdict! {
            "id" => &self.id,
            "uuid" => build_name_uuid(&format!("state/{layer_id}/{id}")),
            "name" => name,
            "speed" => self.speed,
            "loopMode" => &self.loop_mode,
            "propertyValues" => &VarDictionary::new(),
        };
        if !self.clip.is_empty() {
            out.set("clipRef", &self.resolve_clip_ref(&clip_ids));
        }
        if !self.time_source.is_empty() {
            let source = vdict! { "kind" => "expression", "ast" => &self.time_source };
            out.set("timeSource", &source);
        }
        if !self.on_enter.is_empty() {
            out.set("onEnter", &collect_item_manifests(&self.on_enter, &[]));
        }
        out
    }
}
