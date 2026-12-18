use godot::builtin::{GString, VarArray, VarDictionary, vdict};
use godot::classes::Resource;
use godot::meta::ToGodot;
use godot::obj::Base;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_name_uuid;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKEvent)]
pub struct SkEvent {
    base: Base<Resource>,
    #[export]
    id: GString,
    #[export]
    payload: VarDictionary,
}

#[godot_api]
impl SkEvent {
    #[func]
    fn manifest(&self) -> VarDictionary {
        let mut fields = VarArray::new();
        for (key, kind) in self.payload.iter_shared() {
            let field = vdict! {
                "name" => &GString::from(&key.stringify().to_string()),
                "kind" => &GString::from(&kind.stringify().to_string()),
            };
            fields.push(&field.to_variant());
        }
        let id = self.id.to_string();
        let mut out = vdict! {
            "id" => &self.id,
            "uuid" => build_name_uuid(&format!("event/{id}")),
            "name" => &self.id,
        };
        out.set("payloadFields", &fields);
        out
    }
}
