use crate::resource::{SkAction, SkCondition};
use crate::util::collect_item_manifests;
use godot::builtin::{Array, GString, VarDictionary, vdict};
use godot::classes::Resource;
use godot::obj::{Base, Gd};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_name_uuid;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKTransition)]
pub struct SkTransition {
    base: Base<Resource>,
    #[export]
    from_state: GString,
    #[export]
    to_state: GString,
    #[export]
    transition_id: GString,
    #[export]
    when: Array<Option<Gd<SkCondition>>>,
    #[export]
    #[var(hint = ENUM, hint_string = "none,time,percent")]
    #[init(val = GString::from("none"))]
    exit_time_kind: GString,
    #[export]
    exit_time_value: f64,
    #[export(range = (0.0, 60000.0, 1.0, or_greater, suffix = "ms"))]
    duration_ms: f64,
    #[export]
    pause_when_exiting: bool,
    #[export]
    #[var(hint = ENUM, hint_string = "linear,cubic")]
    #[init(val = GString::from("linear"))]
    interpolation: GString,
    #[export]
    #[init(val = GString::from("ease-out"))]
    easing: GString,
    #[export]
    actions: Array<Option<Gd<SkAction>>>,
}

#[godot_api]
impl SkTransition {
    #[func]
    fn manifest(&self, layer_id: GString) -> VarDictionary {
        let id = if self.transition_id.is_empty() {
            format!("{}_to_{}", self.from_state, self.to_state)
        } else {
            self.transition_id.to_string()
        };
        let when = collect_item_manifests(&self.when, &[]);
        let mut out = vdict! {
            "id" => id.as_str(),
            "uuid" => build_name_uuid(&format!("transition/{layer_id}/{id}")),
            "from" => &self.from_state,
            "to" => &self.to_state,
            "when" => &when,
            "durationMs" => self.duration_ms,
            "pauseWhenExiting" => self.pause_when_exiting,
            "interpolation" => &self.interpolation,
            "priority" => 0,
            "easing" => &self.easing,
        };
        if self.exit_time_kind.to_string() != "none" {
            let exit_time = vdict! {
                "kind" => &self.exit_time_kind,
                "value" => self.exit_time_value,
            };
            out.set("exitTime", &exit_time);
        }
        if !self.actions.is_empty() {
            out.set("actions", &collect_item_manifests(&self.actions, &[]));
        }
        out
    }
}
