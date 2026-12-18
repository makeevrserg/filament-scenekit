use crate::resource::SkMatNode;
use crate::util::{is_editable_kind, select_mat_node_schema, split_input_path};
use godot::builtin::{Array, Callable, Color, GString, StringName, VarDictionary, Variant};
use godot::classes::{IResource, Resource};
use godot::meta::ToGodot;
use godot::obj::{Base, Gd, WithBaseField};
use godot::register::info::PropertyUsageFlags;
use godot::register::info::{PropertyHintInfo, PropertyInfo};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::object::SkManifestBuilder;
use sk_godot_manifest::util::build_random_uuid;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKMaterial)]
pub struct SkMaterial {
    base: Base<Resource>,
    #[export]
    uid: GString,
    #[export]
    material_id: GString,
    #[export]
    #[var(rename = materialType, hint = ENUM, hint_string = "lit,unlit", set = set_material_type)]
    #[init(val = GString::from("lit"))]
    material_type: GString,
    #[export]
    #[var(rename = baseColor, set = set_base_color)]
    #[init(val = Color::WHITE)]
    base_color: Color,
    #[export(range=(0.0, 1.0, 0.001))]
    #[var(set = set_metallic)]
    metallic: f64,
    #[export(range=(0.0, 1.0, 0.001))]
    #[var(set = set_roughness)]
    #[init(val = 0.5)]
    roughness: f64,
    #[export(color_no_alpha)]
    #[var(set = set_emissive)]
    #[init(val = Color::BLACK)]
    emissive: Color,
    #[export(range=(0.0, 100000.0, 0.01, or_greater))]
    #[var(rename = emissiveStrength, set = set_emissive_strength)]
    #[init(val = 1.0)]
    emissive_strength: f64,
    #[export]
    #[var(rename = alphaMode, hint = ENUM, hint_string = "opaque,blend,add", set = set_alpha_mode)]
    #[init(val = GString::from("opaque"))]
    alpha_mode: GString,
    #[export]
    #[var(rename = doubleSided, set = set_double_sided)]
    double_sided: bool,
    #[export_group(name = "Rim")]
    #[export]
    #[var(rename = useRim, set = set_use_rim)]
    use_rim: bool,
    #[export(color_no_alpha)]
    #[var(rename = rimColor, set = set_rim_color)]
    #[init(val = Color::from_rgb(0.1, 0.2, 0.45))]
    rim_color: Color,
    #[export(range=(0.0, 16.0, 0.01, or_greater))]
    #[var(rename = rimPower, set = set_rim_power)]
    #[init(val = 3.0)]
    rim_power: f64,
    #[export_group(name = "Diffuse transmission")]
    #[export]
    #[var(rename = useDiffuseTransmission, set = set_use_diffuse_transmission)]
    use_diffuse_transmission: bool,
    #[export(range=(0.0, 1.0, 0.001))]
    #[var(rename = diffuseTransmission, set = set_diffuse_transmission)]
    diffuse_transmission: f64,
    #[export(color_no_alpha)]
    #[var(rename = diffuseTransmissionColor, set = set_diffuse_transmission_color)]
    #[init(val = Color::WHITE)]
    diffuse_transmission_color: Color,
    #[export_group(name = "Transmission and bump")]
    #[export(range=(0.0, 1.0, 0.001))]
    #[var(set = set_transmission)]
    transmission: f64,
    #[export(range=(-10.0, 10.0, 0.001, or_greater, or_less))]
    #[var(rename = bumpHeight, set = set_bump_height)]
    bump_height: f64,
    #[export_group(name = "Graph")]
    #[export]
    #[var(rename = link_baseColor, set = set_link_base_color)]
    link_base_color: GString,
    #[export]
    #[var(set = set_link_emissive)]
    link_emissive: GString,
    #[export]
    #[var(set = set_link_opacity)]
    link_opacity: GString,
    #[export]
    #[var(set = set_link_bump)]
    link_bump: GString,
    #[export]
    #[var(set = set_nodes)]
    nodes: Array<Option<Gd<SkMatNode>>>,
}

impl SkMaterial {
    fn build_changed_callable(&self) -> Callable {
        Callable::from_object_method(&self.to_gd(), "emit_changed")
    }

    fn find_node(&self, node_id: &str) -> Option<Gd<SkMatNode>> {
        self.nodes
            .iter_shared()
            .flatten()
            .find(|node| node.bind().read_id().to_string() == node_id)
    }

    fn build_graph_manifest(&self, image_index: &Callable) -> VarDictionary {
        let mut graph = VarDictionary::new();
        for node in self.nodes.iter_shared().flatten() {
            let id = node.bind().read_id();
            if id.is_empty() {
                continue;
            }
            let manifest = node.bind().manifest_node(image_index.clone());
            graph.set(&id.to_variant(), &manifest);
        }
        graph
    }

    fn build_slot_links(&self) -> VarDictionary {
        let mut slots = VarDictionary::new();
        let pairs = [
            ("baseColor", &self.link_base_color),
            ("emissive", &self.link_emissive),
            ("opacity", &self.link_opacity),
            ("bump", &self.link_bump),
        ];
        for (slot, link) in pairs {
            if !link.is_empty() {
                slots.set(slot, link);
            }
        }
        slots
    }

    fn build_base_manifest(&self, manifest_id: &GString, material_name: &GString) -> VarDictionary {
        let mut out = VarDictionary::new();
        out.set("id", manifest_id);
        out.set("name", material_name);
        out.set("materialType", &self.material_type);
        out.set("baseColor", &SkManifestBuilder::rgba(self.base_color));
        out.set("metallic", self.metallic);
        out.set("roughness", self.roughness);
        out.set("emissive", &SkManifestBuilder::rgb(self.emissive));
        out.set("emissiveStrength", self.emissive_strength);
        out.set("alphaMode", &self.alpha_mode);
        out.set("doubleSided", self.double_sided);
        out
    }

    fn append_optional_sections(&self, out: &mut VarDictionary) {
        if self.use_diffuse_transmission {
            out.set("diffuseTransmission", self.diffuse_transmission);
            out.set(
                "diffuseTransmissionColor",
                &SkManifestBuilder::rgb(self.diffuse_transmission_color),
            );
        }
        if self.use_rim {
            let mut rim = VarDictionary::new();
            rim.set("color", &SkManifestBuilder::rgb(self.rim_color));
            rim.set("power", self.rim_power);
            out.set("rim", &rim);
        }
        if self.transmission > 0.0 {
            out.set("transmission", self.transmission);
        }
        if !self.link_bump.is_empty() {
            out.set("bumpHeight", self.bump_height);
        }
    }
}

#[godot_api]
impl SkMaterial {
    #[func]
    fn ensure_uid(&mut self) {
        if self.uid.is_empty() {
            self.uid = GString::from(&build_random_uuid());
        }
    }

    #[func]
    fn node_by_id(&self, node_id: GString) -> Option<Gd<SkMatNode>> {
        self.find_node(&node_id.to_string())
    }

    #[func]
    fn set_nodes(&mut self, value: Array<Option<Gd<SkMatNode>>>) {
        let callable = self.build_changed_callable();
        for old in self.nodes.iter_shared().flatten() {
            let mut object = old.upcast::<godot::classes::Object>();
            if object.is_connected("changed", &callable) {
                object.disconnect("changed", &callable);
            }
        }
        self.nodes = value;
        for current in self.nodes.iter_shared().flatten() {
            let mut object = current.upcast::<godot::classes::Object>();
            if !object.is_connected("changed", &callable) {
                object.connect("changed", &callable);
            }
        }
        self.base_mut().emit_changed();
    }

    #[func]
    fn manifest(
        &self,
        manifest_id: GString,
        material_name: GString,
        image_index: Callable,
    ) -> VarDictionary {
        let mut out = self.build_base_manifest(&manifest_id, &material_name);
        self.append_optional_sections(&mut out);
        let graph = self.build_graph_manifest(&image_index);
        if !graph.is_empty() {
            out.set("nodes", &graph);
            let slots = self.build_slot_links();
            if !slots.is_empty() {
                out.set("links", &slots);
            }
        }
        out
    }

    #[func]
    fn set_material_type(&mut self, value: GString) {
        self.material_type = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_base_color(&mut self, value: Color) {
        self.base_color = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_metallic(&mut self, value: f64) {
        self.metallic = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_roughness(&mut self, value: f64) {
        self.roughness = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_emissive(&mut self, value: Color) {
        self.emissive = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_emissive_strength(&mut self, value: f64) {
        self.emissive_strength = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_alpha_mode(&mut self, value: GString) {
        self.alpha_mode = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_double_sided(&mut self, value: bool) {
        self.double_sided = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_use_rim(&mut self, value: bool) {
        self.use_rim = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_rim_color(&mut self, value: Color) {
        self.rim_color = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_rim_power(&mut self, value: f64) {
        self.rim_power = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_use_diffuse_transmission(&mut self, value: bool) {
        self.use_diffuse_transmission = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_diffuse_transmission(&mut self, value: f64) {
        self.diffuse_transmission = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_diffuse_transmission_color(&mut self, value: Color) {
        self.diffuse_transmission_color = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_transmission(&mut self, value: f64) {
        self.transmission = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_bump_height(&mut self, value: f64) {
        self.bump_height = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_link_base_color(&mut self, value: GString) {
        self.link_base_color = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_link_emissive(&mut self, value: GString) {
        self.link_emissive = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_link_opacity(&mut self, value: GString) {
        self.link_opacity = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_link_bump(&mut self, value: GString) {
        self.link_bump = value;
        self.base_mut().emit_changed();
    }
}

#[godot_api]
impl IResource for SkMaterial {
    fn on_get_property_list(&mut self) -> Vec<PropertyInfo> {
        let mut out = Vec::new();
        for node in self.nodes.iter_shared().flatten() {
            let bound = node.bind();
            let id = bound.read_id().to_string();
            if id.is_empty() {
                continue;
            }
            let schema = select_mat_node_schema(&bound.read_node_type().to_string());
            for entry in schema.entries() {
                if !is_editable_kind(entry.kind) {
                    continue;
                }
                out.push(PropertyInfo {
                    variant_type: entry.kind,
                    class_name: StringName::default(),
                    property_name: StringName::from(&format!("nodes/{id}/inputs/{}", entry.name)),
                    hint_info: PropertyHintInfo {
                        hint: entry.hint,
                        hint_string: GString::from(&entry.hint_string),
                    },
                    usage: PropertyUsageFlags::EDITOR,
                });
            }
        }
        out
    }

    fn on_get(&self, property: StringName) -> Option<Variant> {
        let path = split_input_path(&property.to_string())?;
        let node = self.find_node(&path.node_id)?;
        let value = node.upcast::<godot::classes::Object>().get(&path.input);
        (!value.is_nil()).then_some(value)
    }

    #[func(gd_self)]
    fn on_set(this: Gd<Self>, property: StringName, value: Variant) -> bool {
        let Some(path) = split_input_path(&property.to_string()) else {
            return false;
        };
        let node = this.bind().find_node(&path.node_id);
        let Some(node) = node else {
            return false;
        };
        node.upcast::<godot::classes::Object>().set(&path.input, &value);
        true
    }
}
