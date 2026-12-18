use crate::util::{select_graph_node_all, select_graph_node_schema};
use godot::builtin::{
    Callable, GString, NodePath, PackedStringArray, StringName, VarArray, VarDictionary, Variant,
};
use godot::classes::{IResource, Resource};
use godot::meta::ToGodot;
use godot::obj::{Base, Gd, WithBaseField};
use godot::register::info::PropertyInfo;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::{build_random_uuid, format_snake_path};
use sk_godot_schema::model::ParamSchema;
use sk_godot_schema::object::SkSchema;
use sk_godot_schema::util::{
    INPUT_PREFIX, assign_param, build_nested_params, build_param_properties, read_param,
    strip_prefix,
};

const RENDER_SETTINGS_TARGET: &str = "/render_settings";

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKGraphNode)]
pub struct SkGraphNode {
    base: Base<Resource>,
    #[export]
    uid: GString,
    values: VarDictionary,
    #[export]
    id: GString,
    #[export]
    #[var(
        rename = type,
        hint = ENUM,
        hint_string = "input,value,result,formula,range,math,mix,steps,compare,threshold,switch,counter,toggle,smooth,property",
        set = set_node_type
    )]
    #[init(val = GString::from("value"))]
    node_type: GString,
    #[export]
    binding: GString,
    #[export]
    links: VarDictionary,
    #[export]
    target: NodePath,
    #[export]
    target_resource: GString,
    #[export]
    pointer: GString,
    #[export]
    ports: PackedStringArray,
}

impl SkGraphNode {
    fn select_schema(&self) -> ParamSchema {
        select_graph_node_schema(&self.node_type.to_string())
    }

    fn build_wired_links(&self) -> VarDictionary {
        let mut wired = VarDictionary::new();
        for (port, target) in self.links.iter_shared() {
            let text = target.stringify().to_string();
            if text.is_empty() {
                continue;
            }
            let (node, wired_port) = text.split_once('.').unwrap_or((text.as_str(), "out"));
            let mut entry = VarDictionary::new();
            entry.set("node", node);
            entry.set("port", wired_port);
            wired.set(&port.stringify().to_variant(), &entry);
        }
        wired
    }

    fn build_property_node(
        &self,
        out: &mut VarDictionary,
        wired: &VarDictionary,
        resolve_target: &Callable,
    ) {
        let target = resolve_target.call(&[self.to_gd().to_variant()]);
        out.set("target", &target);
        let mut list: Vec<String> = self
            .ports
            .as_slice()
            .iter()
            .map(ToString::to_string)
            .collect();
        for port in wired.keys_array().iter_shared() {
            let name = port.stringify().to_string();
            if !list.contains(&name) {
                list.push(name);
            }
        }
        if target.stringify().to_string() == RENDER_SETTINGS_TARGET {
            let mut renamed = VarDictionary::new();
            for (port, entry) in wired.iter_shared() {
                let name = format_snake_path(&port.stringify().to_string());
                renamed.set(&GString::from(&name).to_variant(), &entry);
            }
            if !renamed.is_empty() {
                out.set("links", &renamed);
            }
            list = list.iter().map(|name| format_snake_path(name)).collect();
        }
        let mut ports = VarArray::new();
        for name in list {
            ports.push(&GString::from(&name).to_variant());
        }
        out.set("ports", &ports);
    }
}

#[godot_api]
impl SkGraphNode {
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
        SkSchema::wrap(select_graph_node_schema(&node_type.to_string()))
    }

    #[func]
    fn schema_all() -> Gd<SkSchema> {
        SkSchema::wrap(select_graph_node_all())
    }

    #[func]
    fn set_node_type(&mut self, value: GString) {
        self.node_type = value;
        self.base_mut().notify_property_list_changed();
        self.base_mut().emit_changed();
    }

    #[func]
    fn manifest_node(&self, resolve_target: Callable) -> VarDictionary {
        let mut out = VarDictionary::new();
        out.set("type", &self.node_type);
        out.set("version", 1);
        let node_type = self.node_type.to_string();
        if node_type == "input" {
            out.set("input", &self.binding);
        } else {
            let inputs = build_nested_params(&self.select_schema(), &self.values, None, true);
            if !inputs.is_empty() {
                out.set("inputs", &inputs);
            }
        }
        let wired = self.build_wired_links();
        if !wired.is_empty() {
            out.set("links", &wired);
        }
        if node_type == "property" {
            self.build_property_node(&mut out, &wired, &resolve_target);
        }
        out
    }
}

#[godot_api]
impl IResource for SkGraphNode {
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
        let assigned = assign_param(&mut self.values, &select_graph_node_all(), name, value);
        if assigned {
            self.base_mut().emit_changed();
        }
        assigned
    }

    fn on_get_property_list(&mut self) -> Vec<PropertyInfo> {
        build_param_properties(&self.select_schema(), &self.values, false, INPUT_PREFIX)
    }
}
