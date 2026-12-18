use godot::builtin::{GString, PackedStringArray, VarArray, VarDictionary, Variant, vdict};
use godot::classes::{IResource, Resource};
use godot::meta::ToGodot;
use godot::obj::{Base, WithBaseField};
use godot::register::info::PropertyInfo;
use godot::register::info::PropertyUsageFlags;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_name_uuid;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKBinding)]
pub struct SkBinding {
    base: Base<Resource>,
    #[export]
    id: GString,
    #[export]
    #[var(hint = ENUM, hint_string = "number,bool,trigger,enum", set = set_kind)]
    #[init(val = GString::from("number"))]
    kind: GString,
    #[export]
    default_number: f64,
    #[export]
    default_bool: bool,
    #[export]
    default_text: GString,
    #[export]
    minimum: f64,
    #[export]
    maximum: f64,
    #[export]
    options: PackedStringArray,
    #[export(multiline)]
    doc: GString,
}

impl SkBinding {
    pub fn read_id(&self) -> GString {
        self.id.clone()
    }

    pub fn read_kind(&self) -> GString {
        self.kind.clone()
    }

    fn is_hidden_for_kind(&self, property: &str) -> bool {
        let kind = self.kind.to_string();
        match property {
            "default_number" => kind != "number",
            "default_bool" => kind != "bool",
            "default_text" => kind != "enum",
            "minimum" | "maximum" => kind != "number",
            "options" => kind != "enum",
            _ => false,
        }
    }

    pub fn build_initial_value(&self) -> Variant {
        match self.kind.to_string().as_str() {
            "bool" => self.default_bool.to_variant(),
            "enum" => {
                let first = self.options.as_slice().first();
                match first {
                    Some(option) if self.default_text.is_empty() => option.to_variant(),
                    _ => self.default_text.to_variant(),
                }
            }
            "trigger" => false.to_variant(),
            _ => self.default_number.to_variant(),
        }
    }

    fn build_default_entry(&self) -> VarDictionary {
        match self.kind.to_string().as_str() {
            "trigger" => vdict! { "kind" => "trigger" },
            "bool" => vdict! { "kind" => "bool", "value" => self.default_bool },
            "enum" => vdict! { "kind" => "enum", "value" => &self.build_initial_value() },
            _ => vdict! { "kind" => "number", "value" => self.default_number },
        }
    }

    fn has_number_range(&self) -> bool {
        self.kind.to_string() == "number" && self.minimum != self.maximum
    }

    fn build_options_array(&self) -> VarArray {
        let mut options = VarArray::new();
        for option in self.options.as_slice() {
            options.push(&option.to_variant());
        }
        options
    }
}

#[godot_api]
impl SkBinding {
    #[func]
    fn set_kind(&mut self, value: GString) {
        self.kind = value;
        self.base_mut().notify_property_list_changed();
    }

    #[func]
    fn initial_value(&self) -> Variant {
        self.build_initial_value()
    }

    #[func]
    fn manifest(&self) -> VarDictionary {
        let id = self.id.to_string();
        let mut out = vdict! {
            "id" => &self.id,
            "uuid" => build_name_uuid(&format!("binding/{id}")),
            "kind" => &self.kind,
            "options" => &self.build_options_array(),
        };
        out.set("default", &self.build_default_entry());
        if self.has_number_range() {
            out.set("min", self.minimum);
            out.set("max", self.maximum);
        }
        if !self.doc.is_empty() {
            out.set("doc", &self.doc);
        }
        out
    }
}

#[godot_api]
impl IResource for SkBinding {
    fn on_validate_property(&self, property: &mut PropertyInfo) {
        if self.is_hidden_for_kind(&property.property_name.to_string()) {
            property.usage = PropertyUsageFlags::NONE;
        }
    }
}
