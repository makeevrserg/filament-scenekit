use crate::resource::SkRemap;
use godot::builtin::{GString, StringName, VarDictionary, Variant};
use godot::classes::{Engine, INode3D, Node, Node3D};
use godot::obj::{Base, Gd, Singleton, WithBaseField};
use godot::register::info::PropertyInfo;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;
use sk_godot_schema::model::ParamSchema;
use sk_godot_schema::object::SkSchema;
use sk_godot_schema::util::{
    assign_param, build_param_properties, read_param, select_field_all, select_field_schema,
};

#[derive(GodotClass)]
#[class(tool, init, base = Node3D, rename = SKField)]
pub struct SkField {
    base: Base<Node3D>,
    #[export]
    uid: GString,
    values: VarDictionary,
    #[export]
    #[var(hint = ENUM, hint_string = "sphere,linear,random", set = set_shape_type)]
    #[init(val = GString::from("sphere"))]
    shape_type: GString,
    #[export]
    remap: Option<Gd<SkRemap>>,
    #[export]
    clip_to_shape: bool,
}

impl SkField {
    fn refresh_warnings(block: &Gd<Node>) {
        if block.is_inside_tree() && Engine::singleton().is_editor_hint() {
            block.clone().update_configuration_warnings();
        }
    }

    fn announce_block_changed(this: &Gd<Self>) {
        this.signals().block_changed().emit();
        Self::refresh_warnings(&this.clone().upcast::<Node>());
    }

    fn select_schema(&self) -> ParamSchema {
        select_field_schema(&self.shape_type.to_string())
    }
}

#[godot_api]
impl SkField {
    #[signal]
    pub fn block_changed();

    #[func]
    fn ensure_uid(&mut self) {
        if self.uid.is_empty() {
            self.uid = GString::from(&build_random_uuid());
        }
    }

    #[func]
    fn param_values(&self) -> VarDictionary {
        self.values.clone()
    }

    #[func]
    fn param_schema(&self) -> Gd<SkSchema> {
        SkSchema::wrap(self.select_schema())
    }

    #[func]
    fn set_shape_type(&mut self, value: GString) {
        self.shape_type = value;
        self.base_mut().notify_property_list_changed();
        Self::announce_block_changed(&self.to_gd());
    }
}

#[godot_api]
impl INode3D for SkField {
    fn enter_tree(&mut self) {
        self.ensure_uid();
    }

    fn on_get(&self, property: StringName) -> Option<Variant> {
        read_param(&self.values, &self.select_schema(), &property.to_string())
    }

    #[func(gd_self)]
    fn on_set(mut this: Gd<Self>, property: StringName, value: Variant) -> bool {
        let key = property.to_string();
        let assigned = {
            let mut cloner = this.bind_mut();
            assign_param(&mut cloner.values, &select_field_all(), &key, value)
        };
        if assigned {
            Self::announce_block_changed(&this);
        }
        assigned
    }

    fn on_get_property_list(&mut self) -> Vec<PropertyInfo> {
        build_param_properties(&self.select_schema(), &self.values, true, "")
    }

    fn on_property_get_revert(&self, property: StringName) -> Option<Variant> {
        let schema = self.select_schema();
        let entry = schema.find_entry(&property.to_string())?;
        Some(entry.default.to_param_variant().unwrap_or_default())
    }
}
