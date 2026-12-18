use crate::resource::SkEffectorRef;
use crate::api::BlockWarnings;
use godot::builtin::{
    Array, GString, NodePath, PackedStringArray, StringName, VarDictionary, Variant,
};
use godot::classes::{Engine, INode3D, Node, Node3D};
use godot::obj::{Base, Gd, Singleton, WithBaseField};
use godot::register::info::PropertyInfo;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;
use sk_godot_schema::model::ParamSchema;
use sk_godot_schema::object::SkSchema;
use sk_godot_schema::util::{
    assign_param, build_param_properties, read_param, select_cloner_all, select_cloner_schema,
};
use std::rc::Rc;

#[derive(GodotClass)]
#[class(tool, init, base = Node3D, rename = SKCloner)]
pub struct SkCloner {
    base: Base<Node3D>,
    warnings: Option<Rc<dyn BlockWarnings>>,
    #[export]
    uid: GString,
    values: VarDictionary,
    #[export]
    #[var(hint = ENUM, hint_string = "grid,radial,modules", set = set_mode)]
    #[init(val = GString::from("grid"))]
    mode: GString,
    #[export]
    #[var(hint = ENUM, hint_string = "iterate,random")]
    #[init(val = GString::from("iterate"))]
    select: GString,
    #[export]
    seed: i64,
    #[export]
    sources: Array<NodePath>,
    #[export]
    effectors: Array<Option<Gd<SkEffectorRef>>>,
}

impl SkCloner {
    fn refresh_warnings(block: &Gd<Node>) {
        if block.is_inside_tree() && Engine::singleton().is_editor_hint() {
            block.clone().update_configuration_warnings();
        }
    }

    fn announce_block_changed(this: &Gd<Self>) {
        this.signals().block_changed().emit();
        Self::refresh_warnings(&this.clone().upcast::<Node>());
    }

    pub(crate) fn set_warnings(&mut self, source: Option<Rc<dyn BlockWarnings>>) {
        self.warnings = source;
    }

    fn read_warnings(this: &Gd<Self>) -> PackedStringArray {
        let source = this.bind().warnings.clone();
        source.map_or_else(PackedStringArray::new, |source| {
            source.warnings(&this.clone().upcast::<Node>())
        })
    }

    fn select_schema(&self) -> ParamSchema {
        select_cloner_schema(&self.mode.to_string())
    }
}

#[godot_api]
impl SkCloner {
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
    fn set_mode(&mut self, value: GString) {
        self.mode = value;
        self.base_mut().notify_property_list_changed();
        Self::announce_block_changed(&self.to_gd());
    }
}

#[godot_api]
impl INode3D for SkCloner {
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
            assign_param(&mut cloner.values, &select_cloner_all(), &key, value)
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

    #[func(gd_self)]
    fn get_configuration_warnings(this: Gd<Self>) -> PackedStringArray {
        Self::read_warnings(&this)
    }
}
