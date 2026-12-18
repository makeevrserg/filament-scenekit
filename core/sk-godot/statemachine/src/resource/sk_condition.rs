use crate::model::LegacyValue;
use crate::util::{build_typed_manifest, parse_legacy_value};
use godot::builtin::{GString, StringName, VarDictionary, Variant};
use godot::classes::{IResource, Resource};
use godot::meta::ToGodot;
use godot::obj::Base;
use godot::register::{GodotClass, godot_api};

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKCondition)]
pub struct SkCondition {
    base: Base<Resource>,
    #[export]
    #[var(hint = ENUM, hint_string = "fired,comparison,expression")]
    #[init(val = GString::from("comparison"))]
    kind: GString,
    #[export]
    binding: GString,
    #[export]
    #[var(hint = ENUM, hint_string = "eq,ne,lt,lte,gt,gte")]
    #[init(val = GString::from("eq"))]
    op: GString,
    #[export]
    #[var(hint = ENUM, hint_string = "number,bool,enum")]
    #[init(val = GString::from("bool"))]
    value_kind: GString,
    #[export]
    value_number: f64,
    #[export]
    #[init(val = true)]
    value_bool: bool,
    #[export]
    value_text: GString,
    #[export]
    expression: GString,
}

#[godot_api]
impl SkCondition {
    #[func]
    fn manifest(&self) -> VarDictionary {
        let mut out = VarDictionary::new();
        out.set("kind", &self.kind);
        match self.kind.to_string().as_str() {
            "fired" => out.set("bindingId", &self.binding),
            "expression" => out.set("ast", &self.expression),
            _ => {
                out.set("bindingId", &self.binding);
                out.set("op", &self.op);
                let value = build_typed_manifest(
                    &self.value_kind.to_string(),
                    self.value_number,
                    self.value_bool,
                    &self.value_text.to_string(),
                );
                out.set("value", &value);
            }
        }
        out
    }
}

#[godot_api]
impl IResource for SkCondition {
    fn on_get(&self, property: StringName) -> Option<Variant> {
        if property != StringName::from("value") {
            return None;
        }
        match self.value_kind.to_string().as_str() {
            "bool" => Some(self.value_bool.to_variant()),
            "number" => Some(self.value_number.to_variant()),
            _ => Some(self.value_text.to_variant()),
        }
    }

    fn on_set(&mut self, property: StringName, value: Variant) -> bool {
        if property != StringName::from("value") {
            return false;
        }
        match parse_legacy_value(&value) {
            LegacyValue::Flag(flag) => {
                self.value_kind = GString::from("bool");
                self.value_bool = flag;
            }
            LegacyValue::Number(number) => {
                self.value_kind = GString::from("number");
                self.value_number = number;
            }
            LegacyValue::Text(text) => {
                self.value_kind = GString::from("enum");
                self.value_text = GString::from(&text);
            }
        }
        true
    }
}
