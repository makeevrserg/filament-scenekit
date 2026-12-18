use crate::resource::{SkState, SkTransition};
use crate::util::collect_item_manifests;
use godot::builtin::{Array, GString, VarArray, VarDictionary, Variant, vdict};
use godot::classes::Resource;
use godot::meta::ToGodot;
use godot::obj::{Base, Gd};
use godot::register::{GodotClass, godot_api};

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKLayer)]
pub struct SkLayer {
    base: Base<Resource>,
    #[export]
    id: GString,
    #[export]
    display_name: GString,
    #[export(range = (0.0, 1.0, 0.001))]
    #[init(val = 1.0)]
    weight: f64,
    #[export]
    #[var(hint = ENUM, hint_string = "override,additive")]
    #[init(val = GString::from("override"))]
    blend_mode: GString,
    #[export]
    initial_state: GString,
    #[export]
    states: Array<Option<Gd<SkState>>>,
    #[export]
    transitions: Array<Option<Gd<SkTransition>>>,
}

impl SkLayer {
    fn resolve_initial_state(&self) -> Variant {
        if !self.initial_state.is_empty() {
            return self.initial_state.to_variant();
        }
        let first = self.states.iter_shared().flatten().next();
        let id = first
            .map(|state| state.bind().read_id())
            .unwrap_or_default();
        id.to_variant()
    }
}

#[godot_api]
impl SkLayer {
    #[func]
    fn manifest(&self, clip_ids: VarDictionary) -> VarDictionary {
        let layer_id = self.id.to_variant();
        let state_arguments = [layer_id.clone(), clip_ids.to_variant()];
        let name = if self.display_name.is_empty() {
            &self.id
        } else {
            &self.display_name
        };
        vdict! {
            "id" => &self.id,
            "name" => name,
            "states" => &collect_item_manifests(&self.states, &state_arguments),
            "transitions" => &collect_item_manifests(&self.transitions, &[layer_id]),
            "initialStateId" => &self.resolve_initial_state(),
            "weight" => self.weight,
            "blendMode" => &self.blend_mode,
            "rules" => &VarArray::new(),
        }
    }
}
