use crate::util::{
    build_stop_list, select_mat_node_all, select_mat_node_schema, select_node_version,
};
use godot::builtin::{Callable, GString, StringName, VarArray, VarDictionary, Variant};
use godot::classes::{Gradient, IResource, Resource, Texture2D};
use godot::meta::ToGodot;
use godot::obj::{Base, Gd, WithBaseField};
use godot::register::info::PropertyInfo;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;
use sk_godot_schema::model::ParamSchema;
use sk_godot_schema::object::SkSchema;
use sk_godot_schema::util::{
    INPUT_PREFIX, assign_param, build_nested_params, build_param_properties, read_param,
    strip_prefix,
};

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKMatNode)]
pub struct SkMatNode {
    base: Base<Resource>,
    #[export]
    uid: GString,
    values: VarDictionary,
    #[export]
    #[var(set = set_id)]
    id: GString,
    #[export]
    #[var(
        rename = type,
        hint = ENUM,
        hint_string = "scenekit_color,scenekit_image,scenekit_gradient_generator,scenekit_gradient,mix,scenekit_range,scenekit_color_correction,scenekit_noise,scenekit_transform",
        set = set_node_type
    )]
    #[init(val = GString::from("scenekit_color"))]
    node_type: GString,
    #[export]
    version: i64,
    #[export]
    #[var(set = set_links)]
    links: VarDictionary,
}

impl SkMatNode {
    pub(crate) fn read_id(&self) -> GString {
        self.id.clone()
    }

    pub(crate) fn read_node_type(&self) -> GString {
        self.node_type.clone()
    }

    fn select_schema(&self) -> ParamSchema {
        select_mat_node_schema(&self.node_type.to_string())
    }

    fn pack_gradient(&self, inputs: &mut VarDictionary) {
        let mut packed = inputs
            .get("gradient")
            .and_then(|item| item.try_to::<VarDictionary>().ok())
            .unwrap_or_default();
        let gradient = self
            .values
            .get("gradient")
            .and_then(|item| item.try_to::<Gd<Gradient>>().ok());
        if let Some(gradient) = gradient {
            packed.set("stops", &build_stop_list(Some(&gradient)));
            if !packed.contains_key("interpolation") {
                packed.set("interpolation", "linear");
            }
        }
        if packed.is_empty() {
            inputs.remove("gradient");
        } else {
            inputs.set("gradient", &packed);
        }
    }

    fn build_inputs(&self, image_index: &Callable) -> VarDictionary {
        let mut inputs = build_nested_params(&self.select_schema(), &self.values, None, true);
        let node_type = self.node_type.to_string();
        if node_type == "scenekit_image" {
            let texture = self
                .values
                .get("texture")
                .and_then(|item| item.try_to::<Gd<Texture2D>>().ok());
            if let Some(texture) = texture {
                let mut entry = VarDictionary::new();
                entry.set("texture", &image_index.call(&[texture.to_variant()]));
                inputs.set("texture", &entry);
            }
        } else if node_type == "scenekit_gradient" {
            self.pack_gradient(&mut inputs);
        }
        inputs
    }
}

#[godot_api]
impl SkMatNode {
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
    fn schema_for(node_type: GString) -> Gd<SkSchema> {
        SkSchema::wrap(select_mat_node_schema(&node_type.to_string()))
    }

    #[func]
    fn schema_all() -> Gd<SkSchema> {
        SkSchema::wrap(select_mat_node_all())
    }

    #[func]
    fn gradient_stops(gradient: Option<Gd<Gradient>>) -> VarArray {
        build_stop_list(gradient.as_ref())
    }

    #[func]
    fn set_id(&mut self, value: GString) {
        self.id = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_node_type(&mut self, value: GString) {
        self.node_type = value;
        self.base_mut().notify_property_list_changed();
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_links(&mut self, value: VarDictionary) {
        self.links = value;
        self.base_mut().emit_changed();
    }

    #[func]
    pub(crate) fn manifest_node(&self, image_index: Callable) -> VarDictionary {
        let inputs = self.build_inputs(&image_index);
        let mut out = VarDictionary::new();
        out.set("type", &self.node_type);
        let node_version = select_node_version(&self.node_type.to_string(), self.version);
        if node_version > 0 {
            out.set("version", node_version);
        }
        if !inputs.is_empty() {
            out.set("inputs", &inputs);
        }
        let mut wired = VarDictionary::new();
        for (port, target) in self.links.iter_shared() {
            let text = target.stringify();
            if !text.is_empty() {
                wired.set(&port.stringify().to_variant(), &text.to_variant());
            }
        }
        if !wired.is_empty() {
            out.set("links", &wired);
        }
        out
    }
}

#[godot_api]
impl IResource for SkMatNode {
    fn on_get(&self, property: StringName) -> Option<Variant> {
        let key = property.to_string();
        read_param(
            &self.values,
            &self.select_schema(),
            strip_prefix(INPUT_PREFIX, &key),
        )
    }

    fn on_set(&mut self, property: StringName, value: Variant) -> bool {
        let key = property.to_string();
        let name = strip_prefix(INPUT_PREFIX, &key);
        let assigned = assign_param(&mut self.values, &select_mat_node_all(), name, value);
        if assigned {
            self.base_mut().emit_changed();
        }
        assigned
    }

    fn on_get_property_list(&mut self) -> Vec<PropertyInfo> {
        build_param_properties(&self.select_schema(), &self.values, false, INPUT_PREFIX)
    }
}
