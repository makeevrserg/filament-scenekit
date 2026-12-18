use crate::api::BlockWarnings;
use godot::builtin::{Array, Callable, GString, PackedStringArray, VarDictionary};
use godot::classes::{Engine, INode3D, Node, Node3D, Resource};
use godot::obj::{Base, Gd, Singleton, WithBaseField};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;
use sk_godot_material::resource::SkMaterial;
use sk_godot_schema::object::SkSchema;
use std::rc::Rc;

#[derive(GodotClass)]
#[class(tool, init, base = Node3D, rename = SKMesh)]
pub struct SkMesh {
    base: Base<Node3D>,
    warnings: Option<Rc<dyn BlockWarnings>>,
    #[export]
    uid: GString,
    #[export]
    #[var(hint = RESOURCE_TYPE, hint_string = "SKSphere,SKPlane,SKImportedMesh", set = set_datablock)]
    datablock: Option<Gd<Resource>>,
    #[export]
    #[var(set = set_material)]
    material: Option<Gd<SkMaterial>>,
    #[export]
    #[var(set = set_surface_materials)]
    surface_materials: Array<Option<Gd<SkMaterial>>>,
}

impl SkMesh {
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

    fn build_changed_callable(&self) -> Callable {
        Callable::from_object_method(&self.to_gd(), "on_resource_changed")
    }

    fn announce_changed(&self) {
        Self::announce_block_changed(&self.to_gd());
    }

    fn rewire_changed(
        old: Option<&Gd<Resource>>,
        current: Option<&Gd<Resource>>,
        callable: &Callable,
    ) {
        if let Some(mut old) = old.cloned() {
            let is_connected = old.is_connected("changed", callable);
            if is_connected {
                old.disconnect("changed", callable);
            }
        }
        if let Some(mut current) = current.cloned() {
            let is_connected = current.is_connected("changed", callable);
            if !is_connected {
                current.connect("changed", callable);
            }
        }
    }

    fn disconnect_surfaces(&self) {
        let callable = self.build_changed_callable();
        for old in self.surface_materials.iter_shared().flatten() {
            Self::rewire_changed(Some(&old.upcast()), None, &callable);
        }
    }
}

#[godot_api]
impl SkMesh {
    #[signal]
    pub fn block_changed();

    #[func]
    fn on_resource_changed(&self) {
        self.announce_changed();
    }

    #[func]
    fn ensure_uid(&mut self) {
        if self.uid.is_empty() {
            self.uid = GString::from(&build_random_uuid());
        }
    }

    #[func]
    fn param_values(&self) -> VarDictionary {
        VarDictionary::new()
    }

    #[func]
    fn param_schema(&self) -> Option<Gd<SkSchema>> {
        None
    }

    #[func]
    fn set_datablock(&mut self, value: Option<Gd<Resource>>) {
        Self::rewire_changed(
            self.datablock.as_ref(),
            value.as_ref(),
            &self.build_changed_callable(),
        );
        self.datablock = value;
        self.announce_changed();
    }

    #[func]
    fn set_material(&mut self, value: Option<Gd<SkMaterial>>) {
        let old = self.material.clone().map(Gd::upcast);
        let current = value.clone().map(Gd::upcast);
        Self::rewire_changed(
            old.as_ref(),
            current.as_ref(),
            &self.build_changed_callable(),
        );
        self.material = value;
        self.announce_changed();
    }

    #[func]
    fn set_surface_materials(&mut self, value: Array<Option<Gd<SkMaterial>>>) {
        self.disconnect_surfaces();
        self.surface_materials = value;
        let callable = self.build_changed_callable();
        for current in self.surface_materials.iter_shared().flatten() {
            Self::rewire_changed(None, Some(&current.upcast()), &callable);
        }
        self.announce_changed();
    }
}

#[godot_api]
impl INode3D for SkMesh {
    fn enter_tree(&mut self) {
        self.ensure_uid();
    }

    #[func(gd_self)]
    fn get_configuration_warnings(this: Gd<Self>) -> PackedStringArray {
        Self::read_warnings(&this)
    }
}
