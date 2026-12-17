#![expect(
    clippy::disallowed_types,
    reason = "godot_api macro expansion emits sibling items referencing std::sync::Mutex"
)]

use crate::godot::{SkPerfAudit, SkTimelines};
use crate::model::{ExportedNode, ExporterState, ManifestSceneParts, ScriptValueError};
use crate::util::{
    AnyDictionaryExt, ObjectExt, VarArrayExt, VarDictionaryExt, VariantExt, call_global_static,
    create_global_instance, find_global_script, format_script_text,
};
use godot::builtin::{
    AnyDictionary, Array, Callable, GString, NodePath, PackedByteArray, PackedColorArray,
    PackedFloat32Array, PackedInt32Array, PackedStringArray, PackedVector2Array,
    PackedVector3Array, Quaternion, VarArray, VarDictionary, Variant, VariantType, varray, vdict,
};
use godot::classes::curve::TangentMode;
use godot::classes::file_access::ModeFlags;
use godot::classes::mesh::ArrayType;
use godot::classes::{
    AnimationPlayer, Curve, DirAccess, FileAccess, IRefCounted, Json, Mesh, Node, Node3D, Object,
    Os, ProjectSettings, RefCounted, Resource, Texture2D,
};
use godot::global::{deg_to_rad, godot_error, is_equal_approx};
use godot::meta::ToGodot;
use godot::obj::{Base, EngineEnum, Gd, Singleton};
use godot::register::property::PhantomVar;
use godot::register::{GodotClass, godot_api};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

#[derive(GodotClass)]
#[class(tool, base = RefCounted, rename = SKExporter)]
pub(crate) struct SkExporter {
    #[var(get = read_warnings, set = replace_warnings)]
    warnings: PhantomVar<Variant>,
    state: Rc<RefCell<ExporterState>>,
}

#[godot_api]
impl SkExporter {
    #[func]
    fn read_warnings(&self) -> Variant {
        self.state.borrow().warnings.clone()
    }

    #[func]
    fn replace_warnings(&self, warnings: Variant) {
        if warnings.get_type() != VariantType::PACKED_STRING_ARRAY {
            godot_error!("SKExporter.warnings: expected PackedStringArray");
            return;
        }
        self.state.borrow_mut().warnings = warnings;
    }

    #[func]
    fn repo_root() -> GString {
        let root = Os::singleton().get_environment("SCENEKIT_ROOT");
        if !root.is_empty() {
            return root;
        }
        let addons = ProjectSettings::singleton().globalize_path("res://addons");
        let Some(mut dir) = DirAccess::open(&addons) else {
            return GString::new();
        };
        if !dir.is_link("scenekit") {
            return GString::new();
        }
        let mut target = dir.read_link("scenekit");
        if target.is_relative_path() {
            target = addons.path_join(&target);
        }
        target
            .simplify_path()
            .get_base_dir()
            .get_base_dir()
            .get_base_dir()
    }

    #[func]
    fn output_dir(scene_name: GString) -> GString {
        let root = Self::repo_root();
        if root.is_empty() {
            return GString::new();
        }
        let safe_name = call_global_static("SKUtil", "id_safe", &[scene_name.to_variant()]);
        match safe_name {
            Ok(safe_name) => root
                .path_join("build/scenes")
                .path_join(&safe_name.stringify()),
            Err(error) => {
                godot_error!("SKExporter.output_dir: {error}");
                GString::new()
            }
        }
    }

    #[func]
    fn resolve_export_plan(
        scene: Option<Gd<Node3D>>,
        #[opt(default = "")] out_dir: GString,
        #[opt(default = true)] run_matgen: bool,
    ) -> VarDictionary {
        let base = if out_dir.is_empty() {
            let Some(scene) = scene else {
                godot_error!("SKExporter.resolve_export_plan: scene is null");
                return VarDictionary::new();
            };
            Self::output_dir(GString::from(&scene.get_name()))
        } else {
            out_dir
        };
        let target = base.rstrip("/");
        if target.is_empty() {
            return Self::build_failed_plan(
                &target,
                "no output dir: set SCENEKIT_ROOT to the filament-scenekit checkout, or symlink res://addons/scenekit to <checkout>/scenekit-godot/addons/scenekit",
            );
        }
        let is_bundle_target = target.ends_with(".sks");
        if is_bundle_target && !run_matgen {
            return Self::build_failed_plan(&target, "cannot write .sks bundle with --no-matgen");
        }
        let staging = GString::from(&format!("{target}.staging"));
        let bundle = GString::from(&format!("{target}.sks"));
        let work_dir = if is_bundle_target { &staging } else { &target };
        let bundle_path = if is_bundle_target { &target } else { &bundle };
        vdict! {
            "ok" => true,
            "dir" => &target,
            "is_bundle_target" => is_bundle_target,
            "work_dir" => work_dir,
            "bundle_path" => bundle_path,
            "run_matgen" => run_matgen,
        }
    }

    #[func]
    fn export_scene(
        scene: Option<Gd<Node3D>>,
        #[opt(default = "")] out_dir: GString,
        #[opt(default = true)] run_matgen: bool,
    ) -> VarDictionary {
        let plan = Self::resolve_export_plan(scene.clone(), out_dir, run_matgen);
        if !plan.resolve_entry("ok", false).booleanize() {
            return plan;
        }
        let Some(scene) = scene else {
            godot_error!("SKExporter.export_scene: scene is null");
            return VarDictionary::new();
        };
        let state = Rc::new(RefCell::new(Self::build_initial_state()));
        match Self::export_built_scene(&state, &scene, &plan, run_matgen) {
            Ok(report) => report,
            Err(error) => {
                godot_error!("SKExporter.export_scene: {error}");
                VarDictionary::new()
            }
        }
    }

    #[func]
    fn build(
        &self,
        scene: Option<Gd<Node3D>>,
        #[opt(default = "")] scrub_clip: GString,
    ) -> VarDictionary {
        let Some(scene) = scene else {
            godot_error!("SKExporter.build: scene is null");
            return VarDictionary::new();
        };
        Self::build_scene(&self.state, &scene, &scrub_clip).unwrap_or_else(|error| {
            godot_error!("SKExporter.build: {error}");
            VarDictionary::new()
        })
    }

    #[func]
    fn write_image(&self, built: AnyDictionary, dir: GString, index: i64) {
        let built = built.into_var_dictionary();
        Self::write_built_image(&self.state, &built, &dir, index);
    }

    #[func]
    fn write_manifest_and_files(&self, built: AnyDictionary, dir: GString) -> bool {
        let built = built.into_var_dictionary();
        Self::write_built_files(&built, &dir).unwrap_or_else(|error| {
            godot_error!("SKExporter.write_manifest_and_files: {error}");
            false
        })
    }

    #[func]
    fn tool_steps(dir: GString, #[opt(default = "")] bundle_path: GString) -> Array<VarDictionary> {
        let manifest_path = format!("{dir}/manifest.json");
        let mut pack_args = PackedStringArray::new();
        pack_args.push(&dir);
        if !bundle_path.is_empty() {
            for argument in [
                "--bundle".to_owned(),
                bundle_path.to_string(),
                "--profile".to_owned(),
                "universal".to_owned(),
                "--mobile-materials".to_owned(),
                format!("{dir}/materials-mobile"),
                "--desktop-materials".to_owned(),
                format!("{dir}/materials"),
            ] {
                pack_args.push(&GString::from(&argument));
            }
        }
        let desktop_args = Self::build_string_array(&[
            manifest_path.clone(),
            format!("{dir}/materials"),
            "--compile".to_owned(),
            "desktop".to_owned(),
            "--matc-arg".to_owned(),
            "-a".to_owned(),
            "--matc-arg".to_owned(),
            "opengl".to_owned(),
            "--matc-arg".to_owned(),
            "-a".to_owned(),
            "--matc-arg".to_owned(),
            "vulkan".to_owned(),
        ]);
        let mobile_args = Self::build_string_array(&[
            manifest_path,
            format!("{dir}/materials-mobile"),
            "--compile".to_owned(),
            "android".to_owned(),
        ]);
        let mut steps = Array::new();
        steps.push(&vdict! {
            "key" => "matgen",
            "label" => "Compiling desktop shaders",
            "tool" => "sk-matgen",
            "args" => &desktop_args,
        });
        steps.push(&vdict! {
            "key" => "matgen_mobile",
            "label" => "Compiling mobile shaders",
            "tool" => "sk-matgen",
            "args" => &mobile_args,
        });
        steps.push(&vdict! {
            "key" => "pack",
            "label" => "Packing textures & bundle",
            "tool" => "sk-pack",
            "args" => &pack_args,
        });
        steps
    }

    #[func]
    fn resolve_tool(name: GString) -> VarDictionary {
        let root = Self::repo_root();
        if root.is_empty() {
            let error = GString::from(&format!(
                "{name} not found: set SCENEKIT_ROOT to the filament-scenekit checkout, or symlink res://addons/scenekit to <checkout>/scenekit-godot/addons/scenekit"
            ));
            return vdict! { "ok" => false, "path" => "", "error" => &error };
        }
        let tool = root.path_join("core/target/release").path_join(&name);
        if !FileAccess::file_exists(&tool) {
            let error = GString::from(&format!(
                "{name} not found at {tool}: cargo build --release -p sk-matgen -p sk-pack"
            ));
            return vdict! { "ok" => false, "path" => "", "error" => &error };
        }
        vdict! { "ok" => true, "path" => &tool, "error" => "" }
    }

    #[func]
    fn cleanup_dir(path: GString) {
        Self::remove_dir_recursive(&path);
    }

    #[func]
    fn write(
        &self,
        built: AnyDictionary,
        dir: GString,
        run_matgen: bool,
        #[opt(default = "")] bundle_path: GString,
    ) -> VarDictionary {
        let built = built.into_var_dictionary();
        Self::write_built(&self.state, &built, &dir, run_matgen, &bundle_path).unwrap_or_else(
            |error| {
                godot_error!("SKExporter.write: {error}");
                VarDictionary::new()
            },
        )
    }

    #[func]
    fn pointer_for(&self, target: Option<Gd<Object>>) -> GString {
        let Some(target) = target else {
            return GString::new();
        };
        GString::from(&self.state.borrow().build_pointer(target.instance_id()))
    }

    #[func]
    fn id_of(&self, target: Option<Gd<Object>>) -> GString {
        let Some(target) = target else {
            return GString::new();
        };
        GString::from(&self.state.borrow().read_id(target.instance_id()))
    }

    #[func]
    fn uid_of(&self, target: Option<Gd<Object>>) -> GString {
        let Some(target) = target else {
            return GString::new();
        };
        GString::from(&self.state.borrow().read_uid(target.instance_id()))
    }

    #[func]
    fn material_id(&self, material: Option<Gd<Resource>>) -> GString {
        let material = material.map(Gd::upcast::<Object>);
        Self::assign_material_id(&self.state, material.as_ref())
    }

    #[func]
    fn kind_of(&self, node: Option<Gd<Object>>) -> GString {
        let Some(node) = node else {
            return GString::new();
        };
        GString::from(&self.state.borrow().read_kind(node.instance_id()))
    }

    #[func]
    fn root_node(&self) -> Option<Gd<Node3D>> {
        self.state.borrow().root.clone()
    }

    #[func]
    fn has_material(&self, material: Option<Gd<Resource>>) -> bool {
        material.is_some_and(|material| {
            self.state
                .borrow()
                .find_material_id(material.instance_id())
                .is_some()
        })
    }

    #[constant]
    const MANIFEST_VERSION: i64 = 8;
}

impl SkExporter {
    pub(crate) fn share_state(&self) -> Rc<RefCell<ExporterState>> {
        Rc::clone(&self.state)
    }

    pub(crate) fn push_warning(state: &Rc<RefCell<ExporterState>>, text: &GString) {
        let warnings = state.borrow().warnings.clone();
        if warnings.get_type() == VariantType::PACKED_STRING_ARRAY {
            warnings.call("append", &[text.to_variant()]);
        }
    }

    pub(crate) fn call_util(
        state: &Rc<RefCell<ExporterState>>,
        method: &str,
        arguments: &[Variant],
    ) -> Result<Variant, ScriptValueError> {
        let cached = state.borrow().util_script.clone();
        let script = cached.or_else(|| find_global_script("SKUtil"));
        let Some(script) = script else {
            return Err(ScriptValueError::MissingClass {
                class_name: "SKUtil".to_owned(),
            });
        };
        state.borrow_mut().util_script = Some(script.clone());
        script.call_script_method(method, arguments)
    }

    pub(crate) fn assign_material_id(
        state: &Rc<RefCell<ExporterState>>,
        material: Option<&Gd<Object>>,
    ) -> GString {
        let Some(material) = material else {
            return GString::new();
        };
        let instance_id = material.instance_id();
        let known = state.borrow().find_material_id(instance_id);
        if let Some(id) = known {
            return GString::from(&id);
        }
        let preferred = material
            .read_property("material_id")
            .stringify()
            .to_string();
        let mut current = state.borrow_mut();
        let id = if preferred.is_empty() {
            current.pick_free_material_id()
        } else {
            preferred
        };
        current.material_ids.insert(instance_id, id.clone());
        GString::from(&id)
    }

    fn build_initial_state() -> ExporterState {
        ExporterState {
            warnings: PackedStringArray::new().to_variant(),
            root: None,
            nodes: Array::new(),
            exported: Vec::new(),
            records: HashMap::new(),
            used_uids: HashSet::new(),
            counters: HashMap::new(),
            generators: Array::new(),
            effectors: Array::new(),
            fields: Array::new(),
            lights: Array::new(),
            cameras: Array::new(),
            deformers: Array::new(),
            datablocks: Array::new(),
            materials: Array::new(),
            material_ids: HashMap::new(),
            images: Vec::new(),
            image_index: HashMap::new(),
            util_script: None,
            meshes: VarDictionary::new(),
            files: VarDictionary::new(),
            copies: VarDictionary::new(),
            clip_ids: VarDictionary::new(),
            durations: VarDictionary::new(),
        }
    }

    fn build_failed_plan(target: &GString, warning: &str) -> VarDictionary {
        let mut warnings = PackedStringArray::new();
        warnings.push(warning);
        vdict! {
            "ok" => false,
            "dir" => target,
            "bundle" => "",
            "warnings" => &warnings,
            "matgen" => &VarDictionary::new(),
            "pack" => &VarDictionary::new(),
        }
    }

    fn build_string_array(values: &[String]) -> PackedStringArray {
        let mut array = PackedStringArray::new();
        for value in values {
            array.push(&GString::from(value));
        }
        array
    }

    fn find_player(scene: &Gd<Node3D>) -> Option<Gd<AnimationPlayer>> {
        if scene.is_script_class("SKScene") {
            let path = scene.read_property("animation_player");
            if !path.stringify().is_empty() {
                let path = path.try_to_relaxed::<NodePath>().unwrap_or_default();
                let player = scene
                    .get_node_or_null(&path)
                    .and_then(|node| node.try_cast::<AnimationPlayer>().ok());
                if player.is_some() {
                    return player;
                }
            }
        }
        scene
            .get_children()
            .iter_shared()
            .find_map(|child| child.try_cast::<AnimationPlayer>().ok())
    }

    fn check_rest_state(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
    ) -> Result<(), ScriptValueError> {
        let Some(player) = Self::find_player(scene) else {
            return Ok(());
        };
        let assigned = player.get_assigned_animation();
        if assigned.is_empty() {
            return Ok(());
        }
        let position = player.get_current_animation_position();
        if position > 0.0001 && assigned != "RESET" {
            let text = format_script_text(
                "AnimationPlayer '%s' sits at %.3f s of '%s': animated node and resource properties are exported at their current values, not their rest values. Rewind it to 0 before exporting.",
                &varray![&player.get_name(), position, &assigned],
            )?;
            Self::push_warning(state, &text);
        }
        Ok(())
    }

    fn resolve_root_path(root: Option<&Gd<Node3D>>, node: &Gd<Node3D>) -> NodePath {
        root.map(|root| root.get_path_to(node)).unwrap_or_default()
    }

    fn assign_node_uid(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
    ) -> Result<GString, ScriptValueError> {
        let root = state.borrow().root.clone();
        let mut uid = if node.is_script_class("SKBlock") || node.is_script_class("SKCamera") {
            node.call_script_method("ensure_uid", &[])?;
            node.read_property("uid").stringify()
        } else {
            let path = Self::resolve_root_path(root.as_ref(), node);
            let seed = format!("node/{path}");
            Self::call_util(state, "uuid_from", &[seed.to_variant()])?.stringify()
        };
        let is_used = state.borrow().used_uids.contains(&uid.to_string());
        if is_used {
            let path = Self::resolve_root_path(root.as_ref(), node);
            let seed = format!("{uid}{path}");
            let replacement = Self::call_util(state, "uuid_from", &[seed.to_variant()])?;
            let replacement = replacement.stringify();
            let text = format_script_text(
                "duplicate uid %s on %s, exported as %s",
                &varray![&uid, &path, &replacement],
            )?;
            Self::push_warning(state, &text);
            uid = replacement;
        }
        state.borrow_mut().used_uids.insert(uid.to_string());
        Ok(uid)
    }

    fn classify_node_kind(node: &Gd<Node3D>) -> &'static str {
        if node.is_script_class("SKMesh") {
            return "mesh";
        }
        if node.is_script_class("SKCloner") {
            return "cloner";
        }
        if node.is_script_class("SKEffector") {
            return "effector";
        }
        if node.is_script_class("SKField") {
            return "field";
        }
        if node.is_script_class("SKLight") {
            return "light";
        }
        if node.is_script_class("SKLSystem") {
            return "lsystem";
        }
        if node.is_script_class("SKDeformer") {
            return "deformer";
        }
        if node.is_class("Camera3D") {
            return "camera";
        }
        "group"
    }

    fn build_quaternion_components(node: &Gd<Node3D>) -> VarArray {
        let rotation = node
            .get_basis()
            .to_variant()
            .call("get_rotation_quaternion", &[])
            .call("normalized", &[]);
        let quaternion = rotation.try_to::<Quaternion>().unwrap_or_default();
        varray![
            f64::from(quaternion.x),
            f64::from(quaternion.y),
            f64::from(quaternion.z),
            f64::from(quaternion.w),
        ]
    }

    fn record_node(state: &Rc<RefCell<ExporterState>>, node: &Gd<Node3D>, record: ExportedNode) {
        let mut current = state.borrow_mut();
        let instance_id = node.instance_id();
        if !current.records.contains_key(&instance_id) {
            current.exported.push(node.clone());
        }
        current.records.insert(instance_id, record);
    }

    fn append_child_index(
        state: &Rc<RefCell<ExporterState>>,
        parent_index: usize,
        index: usize,
    ) -> Result<(), ScriptValueError> {
        let nodes = state.borrow().nodes.clone();
        let parent = nodes.get(parent_index).ok_or(ScriptValueError::Index {
            index: parent_index,
            size: nodes.len(),
        })?;
        let mut children = parent.read_entry("children")?.to_script_array()?;
        children.push(index as i64);
        Ok(())
    }

    fn advance_counter(state: &Rc<RefCell<ExporterState>>, kind: &str) -> i64 {
        let mut current = state.borrow_mut();
        let counter = current.counters.entry(kind.to_owned()).or_insert(0);
        *counter += 1;
        *counter
    }

    fn advance_lsystem_id(state: &Rc<RefCell<ExporterState>>, node: &Gd<Node3D>) -> String {
        let number = Self::advance_counter(state, "generator");
        let generator_id = node.read_property("generator_id").stringify();
        if generator_id.is_empty() {
            format!("lsystem_{number}")
        } else {
            generator_id.to_string()
        }
    }

    fn export_mesh_datablock(
        node: &Gd<Node3D>,
        entry: &mut VarDictionary,
    ) -> Result<(), ScriptValueError> {
        let Some(datablock) = node.read_property("datablock").to_object() else {
            return Ok(());
        };
        datablock.call_script_method("ensure_uid", &[])?;
        entry.set("datablock", &datablock.read_property("uid"));
        Ok(())
    }

    fn assign_kind_id(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
        kind: &str,
        entry: &mut VarDictionary,
    ) -> Result<(), ScriptValueError> {
        let id = match kind {
            "effector" => {
                let effector_type = node.read_property("type").stringify();
                let number = Self::advance_counter(state, "effector");
                format!("{effector_type}_{number}")
            }
            "field" => {
                let shape_type = node.read_property("shape_type").stringify();
                let number = Self::advance_counter(state, "field");
                format!("{shape_type}_field_{number}")
            }
            "cloner" => format!("cloner_{}", Self::advance_counter(state, "generator")),
            "lsystem" => Self::advance_lsystem_id(state, node),
            "light" => format!("light_{}", Self::advance_counter(state, "light")),
            "camera" => format!("camera_{}", Self::advance_counter(state, "camera")),
            "deformer" => format!("bend_{}", Self::advance_counter(state, "deformer")),
            "mesh" => {
                Self::export_mesh_datablock(node, entry)?;
                return Ok(());
            }
            _ => return Ok(()),
        };
        let key = match kind {
            "cloner" | "lsystem" => "generator",
            "deformer" => "deformer",
            other => other,
        };
        if let Some(record) = state.borrow_mut().records.get_mut(&node.instance_id()) {
            record.id = Some(id.clone());
        }
        entry.set(key, &GString::from(&id));
        Ok(())
    }

    fn export_node(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
        parent_index: Option<usize>,
    ) -> Result<usize, ScriptValueError> {
        let index = state.borrow().nodes.len();
        let uid = Self::assign_node_uid(state, node)?;
        let kind = Self::classify_node_kind(node);
        let rotation = node.get_rotation();
        let mut entry = vdict! {
            "uid" => &uid,
            "kind" => kind,
            "name" => &GString::from(&node.get_name()),
            "translation" => &Self::call_util(state, "vec3", &[node.get_position().to_variant()])?,
            "rotation" => &Self::build_quaternion_components(node),
            "scale" => &Self::call_util(state, "vec3", &[node.get_scale().to_variant()])?,
            "children" => &VarArray::new(),
            "visible" => node.is_visible(),
        };
        if !rotation.is_zero_approx() {
            entry.set(
                "rotationEuler",
                &Self::call_util(state, "vec3", &[rotation.to_variant()])?,
            );
            let order = Self::call_util(state, "rotation_order", &[node.to_variant()])?;
            if !order.compare_text("xyz")? {
                let repeated = Self::call_util(state, "rotation_order", &[node.to_variant()])?;
                entry.set("rotationOrder", &repeated);
            }
        }
        state.borrow_mut().nodes.push(&entry);
        let record = ExportedNode {
            kind: kind.to_owned(),
            uid: uid.to_string(),
            index,
            id: None,
        };
        Self::record_node(state, node, record);
        if let Some(parent_index) = parent_index {
            Self::append_child_index(state, parent_index, index)?;
        }
        Self::assign_kind_id(state, node, kind, &mut entry)?;
        Ok(index)
    }

    fn walk(
        state: &Rc<RefCell<ExporterState>>,
        parent: &Gd<Node>,
        parent_index: Option<usize>,
    ) -> Result<(), ScriptValueError> {
        for child in parent.get_children().iter_shared() {
            let Ok(node) = child.try_cast::<Node3D>() else {
                continue;
            };
            let index = Self::export_node(state, &node, parent_index)?;
            Self::walk(state, &node.upcast::<Node>(), Some(index))?;
        }
        Ok(())
    }

    fn register_image(state: &Rc<RefCell<ExporterState>>, texture: Gd<Texture2D>) -> i64 {
        let mut current = state.borrow_mut();
        let instance_id = texture.instance_id();
        if let Some(index) = current.image_index.get(&instance_id) {
            return *index;
        }
        current.images.push(texture);
        let index = current.images.len() as i64 - 1;
        current.image_index.insert(instance_id, index);
        index
    }

    fn build_image_callable(state: &Rc<RefCell<ExporterState>>) -> Callable {
        let state = Rc::clone(state);
        Callable::from_fn("register_image", move |arguments: &[&Variant]| {
            let texture = arguments
                .first()
                .and_then(|texture| texture.try_to::<Gd<Texture2D>>().ok());
            let Some(texture) = texture else {
                godot_error!("SKExporter._register_image: expected Texture2D");
                return Variant::nil();
            };
            Self::register_image(&state, texture).to_variant()
        })
    }

    fn append_material_manifest(
        state: &Rc<RefCell<ExporterState>>,
        material: &Gd<Object>,
        id: &GString,
        fallback_label: &GString,
    ) -> Result<(), ScriptValueError> {
        material.call_script_method("ensure_uid", &[])?;
        let resource_name = material.read_property("resource_name").stringify();
        let label = if resource_name.is_empty() {
            fallback_label.clone()
        } else {
            resource_name
        };
        let image_index = Self::build_image_callable(state);
        let arguments = [
            id.to_variant(),
            label.to_variant(),
            image_index.to_variant(),
        ];
        let manifest = material
            .call_script_method("manifest", &arguments)?
            .to_script_dictionary()?;
        state.borrow_mut().materials.push(&manifest);
        Ok(())
    }

    fn register_material(
        state: &Rc<RefCell<ExporterState>>,
        material: Option<&Gd<Object>>,
        node: &Gd<Node3D>,
    ) -> Result<(), ScriptValueError> {
        let Some(material) = material else {
            return Ok(());
        };
        let id = Self::assign_material_id(state, Some(material));
        if state.borrow().has_material_manifest(&id.to_string()) {
            return Ok(());
        }
        let node_name = GString::from(&node.get_name());
        Self::append_material_manifest(state, material, &id, &node_name)
    }

    fn read_positions(arrays: &VarArray) -> Result<PackedVector3Array, ScriptValueError> {
        let positions = arrays.read_element(ArrayType::VERTEX.ord() as usize)?;
        let Ok(vertices) = positions.try_to::<PackedVector3Array>() else {
            return Err(ScriptValueError::Convert {
                expected: "PackedVector3Array",
                found: positions.get_type(),
            });
        };
        Ok(vertices)
    }

    fn append_attribute(
        bytes: &mut PackedByteArray,
        kind: &str,
        element: &str,
        count: usize,
        data: &PackedByteArray,
        uri: &GString,
        semantic_set: Option<i64>,
    ) -> VarDictionary {
        let offset = bytes.len() as i64;
        bytes.extend_array(data);
        let mut semantic = vdict! { "kind" => kind };
        if let Some(set) = semantic_set {
            semantic.set("set", set);
        }
        let location = vdict! {
            "uri" => uri,
            "byteOffset" => offset,
            "byteLength" => data.len() as i64,
        };
        vdict! {
            "semantic" => &semantic,
            "componentType" => "f32",
            "elementType" => element,
            "count" => count as i64,
            "data" => &location,
        }
    }

    fn find_vector3_array(value: &Variant) -> Option<PackedVector3Array> {
        if value.get_type() != VariantType::PACKED_VECTOR3_ARRAY {
            return None;
        }
        value.try_to::<PackedVector3Array>().ok()
    }

    fn find_vector2_array(value: &Variant) -> Option<PackedVector2Array> {
        if value.get_type() != VariantType::PACKED_VECTOR2_ARRAY {
            return None;
        }
        value.try_to::<PackedVector2Array>().ok()
    }

    fn find_color_array(value: &Variant) -> Option<PackedColorArray> {
        if value.get_type() != VariantType::PACKED_COLOR_ARRAY {
            return None;
        }
        value.try_to::<PackedColorArray>().ok()
    }

    fn build_color_floats(colors: &PackedColorArray) -> PackedFloat32Array {
        let mut floats = PackedFloat32Array::new();
        for color in colors.as_slice() {
            floats.push(color.r);
            floats.push(color.g);
            floats.push(color.b);
            floats.push(color.a);
        }
        floats
    }

    fn find_attribute_bytes(
        arrays: &VarArray,
        slot: ArrayType,
        count: usize,
    ) -> Result<Option<PackedByteArray>, ScriptValueError> {
        let value = arrays.read_element(slot.ord() as usize)?;
        let bytes = match slot {
            ArrayType::NORMAL => Self::find_vector3_array(&value)
                .filter(|normals| normals.len() == count)
                .map(|normals| normals.to_byte_array()),
            ArrayType::TEX_UV => Self::find_vector2_array(&value)
                .filter(|uvs| uvs.len() == count)
                .map(|uvs| uvs.to_byte_array()),
            _ => Self::find_color_array(&value)
                .filter(|colors| colors.len() == count)
                .map(|colors| Self::build_color_floats(&colors).to_byte_array()),
        };
        Ok(bytes)
    }

    fn build_index_array(indices: &Variant, count: usize) -> PackedInt32Array {
        if indices.get_type() == VariantType::PACKED_INT32_ARRAY {
            let given = indices.try_to::<PackedInt32Array>().unwrap_or_default();
            if !given.is_empty() {
                return given;
            }
        }
        let mut generated = PackedInt32Array::new();
        for index in 0..count {
            generated.push(index as i32);
        }
        generated
    }

    fn append_indices(
        bytes: &mut PackedByteArray,
        indices: &Variant,
        count: usize,
        uri: &GString,
    ) -> VarDictionary {
        let index_array = Self::build_index_array(indices, count);
        let offset = bytes.len() as i64;
        let index_bytes = index_array.to_byte_array();
        bytes.extend_array(&index_bytes);
        let data = vdict! {
            "uri" => uri,
            "byteOffset" => offset,
            "byteLength" => index_bytes.len() as i64,
        };
        vdict! {
            "componentType" => "u32",
            "count" => index_array.len() as i64,
            "data" => &data,
        }
    }

    fn build_surface_primitive(
        arrays: &VarArray,
        uri: &GString,
        bytes: &mut PackedByteArray,
    ) -> Result<VarDictionary, ScriptValueError> {
        let positions = Self::read_positions(arrays)?;
        let count = positions.len();
        let mut attributes = VarArray::new();
        let position_bytes = positions.to_byte_array();
        attributes.push(&Self::append_attribute(
            bytes,
            "position",
            "vec3",
            count,
            &position_bytes,
            uri,
            None,
        ));
        let normals = Self::find_attribute_bytes(arrays, ArrayType::NORMAL, count)?;
        if let Some(normal_bytes) = normals {
            attributes.push(&Self::append_attribute(
                bytes,
                "normal",
                "vec3",
                count,
                &normal_bytes,
                uri,
                None,
            ));
        }
        let uvs = Self::find_attribute_bytes(arrays, ArrayType::TEX_UV, count)?;
        if let Some(uv_bytes) = uvs {
            attributes.push(&Self::append_attribute(
                bytes,
                "texCoord",
                "vec2",
                count,
                &uv_bytes,
                uri,
                Some(0),
            ));
        }
        let colors = Self::find_attribute_bytes(arrays, ArrayType::COLOR, count)?;
        if let Some(color_bytes) = colors {
            attributes.push(&Self::append_attribute(
                bytes,
                "color",
                "vec4",
                count,
                &color_bytes,
                uri,
                Some(0),
            ));
        }
        let indices = arrays.read_element(ArrayType::INDEX.ord() as usize)?;
        let index_entry = Self::append_indices(bytes, &indices, count, uri);
        Ok(vdict! {
            "topology" => "triangles",
            "attributes" => &attributes,
            "indices" => &index_entry,
        })
    }

    fn import_mesh(
        state: &Rc<RefCell<ExporterState>>,
        block_uid: &GString,
        mesh: &Gd<Mesh>,
        entry: &mut VarDictionary,
        material_id: &GString,
        node: &Gd<Node3D>,
    ) -> Result<(), ScriptValueError> {
        let uri = GString::from(&format!("assets/datablocks/{block_uid}.bin"));
        let mut bytes = PackedByteArray::new();
        let mut primitives = VarArray::new();
        for surface in 0..mesh.get_surface_count() {
            let arrays = mesh.surface_get_arrays(surface);
            let mut primitive = Self::build_surface_primitive(&arrays, &uri, &mut bytes)?;
            let surface_materials = node.read_property("surface_materials").to_script_array()?;
            let surface_material = usize::try_from(surface)
                .ok()
                .and_then(|position| surface_materials.get(position))
                .and_then(|material| material.to_object());
            let surface_id = match surface_material {
                Some(surface_material) => Self::assign_material_id(state, Some(&surface_material)),
                None => material_id.clone(),
            };
            if !surface_id.is_empty() {
                primitive.set("material", &surface_id);
            }
            primitives.push(&primitive);
        }
        entry.set("primitives", &primitives);
        let provenance = vdict! {
            "sourceAssetId" => &GString::from(&format!("mesh:{block_uid}")),
            "sourceNode" => block_uid,
        };
        entry.set("provenance", &provenance);
        state.borrow_mut().files.set(&uri, &bytes);
        Ok(())
    }

    fn build_datablock(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
        block: &Gd<Object>,
        material_id: &GString,
    ) -> Result<Option<VarDictionary>, ScriptValueError> {
        let mut primitive = vdict! { "topology" => "triangles", "attributes" => &VarArray::new() };
        if !material_id.is_empty() {
            primitive.set("material", material_id);
        }
        let block_uid = block.read_property("uid");
        let mut entry = vdict! {
            "uid" => &block_uid,
            "name" => &GString::from(&node.get_name()),
            "primitives" => &varray![&primitive],
        };
        if block.is_script_class("SKSphere") {
            let procedural = vdict! {
                "type" => "sphere",
                "radius" => &block.read_property("radius"),
                "segments" => &block.read_property("segments"),
                "topology" => &block.read_property("topology"),
            };
            entry.set("procedural", &procedural);
        } else if block.is_script_class("SKPlane") {
            let size = Self::call_util(state, "json_value", &[block.read_property("size")])?;
            let segment_count = block.read_property("segments");
            let segments = Self::call_util(state, "json_value", &[segment_count])?;
            let procedural = vdict! {
                "type" => "plane",
                "size" => &size,
                "segments" => &segments,
                "orientation" => &block.read_property("orientation"),
            };
            entry.set("procedural", &procedural);
        } else if block.is_script_class("SKImportedMesh") {
            let mesh = block.read_property("mesh");
            let Ok(mesh_resource) = mesh.try_to::<Gd<Mesh>>() else {
                let message = format!("{}: imported mesh has no Mesh", node.get_name());
                let text = GString::from(&message);
                Self::push_warning(state, &text);
                return Ok(None);
            };
            Self::import_mesh(
                state,
                &block_uid.stringify(),
                &mesh_resource,
                &mut entry,
                material_id,
                node,
            )?;
            state.borrow_mut().meshes.set(&block_uid, &mesh);
        }
        Ok(Some(entry))
    }

    fn define_mesh(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
        seen: &mut HashMap<String, GString>,
    ) -> Result<(), ScriptValueError> {
        let Some(block) = node.read_property("datablock").to_object() else {
            let text = GString::from(&format!("{}: mesh has no datablock", node.get_name()));
            Self::push_warning(state, &text);
            return Ok(());
        };
        let material = node.read_property("material").to_object();
        let material_id = Self::assign_material_id(state, material.as_ref());
        Self::register_material(state, material.as_ref(), node)?;
        let surface_materials = node.read_property("surface_materials").to_script_array()?;
        for surface_material in surface_materials.iter_shared() {
            Self::register_material(state, surface_material.to_object().as_ref(), node)?;
        }
        let block_uid = block.read_property("uid").stringify();
        if let Some(seen_id) = seen.get(&block_uid.to_string()) {
            if *seen_id != material_id {
                let text = format_script_text(
                    "%s: shares datablock %s with another mesh that uses material '%s'; the first material wins",
                    &varray![&node.get_name(), &block_uid, seen_id],
                )?;
                Self::push_warning(state, &text);
            }
            return Ok(());
        }
        seen.insert(block_uid.to_string(), material_id.clone());
        let Some(entry) = Self::build_datablock(state, node, &block, &material_id)? else {
            return Ok(());
        };
        state.borrow_mut().datablocks.push(&entry);
        Ok(())
    }

    fn resolve_uid(
        state: &Rc<RefCell<ExporterState>>,
        from: &Gd<Node>,
        path: &NodePath,
    ) -> Result<Variant, ScriptValueError> {
        if path.is_empty() {
            return Ok(Variant::nil());
        }
        let target = from.get_node_or_null(path);
        let uid = target.and_then(|target| {
            let current = state.borrow();
            let instance_id = target.instance_id();
            current
                .has_uid(instance_id)
                .then(|| current.read_uid(instance_id))
        });
        if let Some(uid) = uid {
            return Ok(GString::from(&uid).to_variant());
        }
        let text = format_script_text(
            "%s: path %s does not resolve to an exported node",
            &varray![&from.get_name(), path],
        )?;
        Self::push_warning(state, &text);
        Ok(Variant::nil())
    }

    fn resolve_uid_at(
        state: &Rc<RefCell<ExporterState>>,
        from: &Gd<Node3D>,
        path: &Variant,
    ) -> Result<Variant, ScriptValueError> {
        let path = path
            .try_to_relaxed::<NodePath>()
            .map_err(|_| ScriptValueError::Convert {
                expected: "NodePath",
                found: path.get_type(),
            })?;
        Self::resolve_uid(state, &from.clone().upcast::<Node>(), &path)
    }

    fn build_resolve_callable(state: &Rc<RefCell<ExporterState>>, from: &Gd<Node3D>) -> Callable {
        let state = Rc::clone(state);
        let from = from.clone();
        Callable::from_fn("resolve_uid", move |arguments: &[&Variant]| {
            let path = arguments
                .first()
                .map_or_else(Variant::nil, |path| (*path).clone());
            Self::resolve_uid_at(&state, &from, &path).unwrap_or_else(|error| {
                godot_error!("SKExporter._resolve_uid: {error}");
                Variant::nil()
            })
        })
    }

    fn read_nested_section(
        node: &Gd<Node3D>,
        resolve: Option<Callable>,
        section: &str,
    ) -> Result<VarDictionary, ScriptValueError> {
        let schema_variant = node.call_script_method("param_schema", &[])?;
        let values = node.call_script_method("param_values", &[])?;
        let schema = schema_variant
            .to_object()
            .ok_or(ScriptValueError::Convert {
                expected: "SKSchema",
                found: schema_variant.get_type(),
            })?;
        let mut arguments = vec![values];
        if let Some(resolve) = resolve {
            arguments.push(resolve.to_variant());
        }
        let nested = schema
            .call_script_method("nested", &arguments)?
            .to_script_dictionary()?;
        nested
            .resolve_entry(section, VarDictionary::new())
            .to_script_dictionary()
    }

    fn collect_cloner_sources(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
    ) -> Result<VarArray, ScriptValueError> {
        let mut sources = VarArray::new();
        let paths = node.read_property("sources").to_script_array()?;
        if !paths.is_empty() {
            for path in paths.iter_shared() {
                let uid = Self::resolve_uid_at(state, node, &path)?;
                if !uid.is_nil() {
                    sources.push(&uid);
                }
            }
            return Ok(sources);
        }
        for child in node.get_children().iter_shared() {
            if !child.is_class("Node3D") {
                continue;
            }
            let current = state.borrow();
            let kind = current.read_kind(child.instance_id());
            if kind == "mesh" || kind == "group" {
                sources.push(&GString::from(&current.read_uid(child.instance_id())));
            }
        }
        Ok(sources)
    }

    fn build_cloner_generator(
        id: &GString,
        uid: &GString,
        name: &GString,
        cloner: &VarDictionary,
    ) -> VarDictionary {
        let values = vdict! {
            "angle" => 25.7,
            "move" => 0.12,
            "scale" => 0.02,
            "tropism" => 0.05,
            "randomness" => 0,
            "seed" => 1337,
            "moveMultiplier" => 0.9,
            "angleMultiplier" => 1,
            "scaleMultiplier" => 0.8,
            "growAngle" => true,
            "growScale" => true,
            "growMove" => true,
        };
        let curve = vdict! { "type" => "catmull_rom", "subdivisions" => 4, "tension" => 0.5 };
        let render = vdict! {
            "mode" => "sweep",
            "radial" => 6,
            "capEnds" => true,
            "capStyle" => "flat",
            "start" => 0,
            "end" => 1,
            "offset" => 0,
        };
        vdict! {
            "id" => id,
            "uuid" => uid,
            "name" => name,
            "kind" => "cloner",
            "premise" => "F",
            "rules" => "",
            "contextIgnore" => "",
            "growth" => 5,
            "values" => &values,
            "curve" => &curve,
            "render" => &render,
            "cloner" => cloner,
        }
    }

    fn build_cloner(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
    ) -> Result<VarDictionary, ScriptValueError> {
        let resolve = Self::build_resolve_callable(state, node);
        let mut cloner = Self::read_nested_section(node, Some(resolve), "cloner")?;
        let sources = Self::collect_cloner_sources(state, node)?;
        let mut refs = VarArray::new();
        for reference in node
            .read_property("effectors")
            .to_script_array()?
            .iter_shared()
        {
            let Some(reference) = reference.to_object() else {
                continue;
            };
            let uid = Self::resolve_uid_at(state, node, &reference.read_property("node"))?;
            if !uid.is_nil() {
                let enabled = reference.read_property("enabled");
                refs.push(&vdict! { "type" => "ref", "node" => &uid, "enabled" => &enabled });
            }
        }
        let mut distribution = cloner
            .resolve_entry("distribution", VarDictionary::new())
            .to_script_dictionary()?;
        distribution.set("mode", &node.read_property("mode"));
        cloner.set("distribution", &distribution);
        cloner.set("sources", &sources);
        cloner.set("select", &node.read_property("select"));
        cloner.set("seed", &node.read_property("seed"));
        cloner.set("effectors", &refs);
        let id = GString::from(&state.borrow().read_id(node.instance_id()));
        let uid = GString::from(&state.borrow().read_uid(node.instance_id()));
        Ok(Self::build_cloner_generator(
            &id,
            &uid,
            &GString::from(&node.get_name()),
            &cloner,
        ))
    }

    fn build_lsystem(state: &Rc<RefCell<ExporterState>>, node: &Gd<Node3D>) -> VarDictionary {
        let id = GString::from(&state.borrow().read_id(node.instance_id()));
        let uid = GString::from(&state.borrow().read_uid(node.instance_id()));
        vdict! {
            "id" => &id,
            "uuid" => &uid,
            "name" => &GString::from(&node.get_name()),
            "kind" => "lsystem",
            "premise" => &node.read_property("premise"),
            "rules" => &node.read_property("rules"),
            "contextIgnore" => &node.read_property("contextIgnore"),
            "growth" => &node.read_property("growth"),
            "values" => &node.read_property("values"),
            "params" => &node.read_property("params"),
            "curve" => &node.read_property("curve"),
            "render" => &node.read_property("render"),
            "modules" => &node.read_property("modules"),
            "pens" => &node.read_property("pens"),
            "pulse" => &node.read_property("pulse"),
        }
    }

    fn define_generator(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
        kind: &str,
    ) -> Result<VarDictionary, ScriptValueError> {
        if kind == "cloner" {
            return Self::build_cloner(state, node);
        }
        Ok(Self::build_lsystem(state, node))
    }

    fn build_effector(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
    ) -> Result<VarDictionary, ScriptValueError> {
        let resolve = Self::build_resolve_callable(state, node);
        let mut params = Self::read_nested_section(node, Some(resolve), "params")?;
        params.set("type", &node.read_property("type"));
        let mut refs = VarArray::new();
        for reference in node
            .read_property("fields")
            .to_script_array()?
            .iter_shared()
        {
            let Some(reference) = reference.to_object() else {
                continue;
            };
            let uid = Self::resolve_uid_at(state, node, &reference.read_property("node"))?;
            if !uid.is_nil() {
                refs.push(&vdict! {
                    "kind" => "field",
                    "node" => &uid,
                    "enabled" => &reference.read_property("enabled"),
                    "opacity" => &reference.read_property("opacity"),
                    "blend" => &reference.read_property("blend"),
                    "value" => &reference.read_property("value"),
                    "color" => &reference.read_property("color"),
                    "direction" => &reference.read_property("direction"),
                });
            }
        }
        let id = GString::from(&state.borrow().read_id(node.instance_id()));
        let uid = GString::from(&state.borrow().read_uid(node.instance_id()));
        let color = vdict! {
            "mode" => &node.read_property("color_mode"),
            "blending" => &node.read_property("color_blending"),
        };
        Ok(vdict! {
            "id" => &id,
            "uuid" => &uid,
            "name" => &GString::from(&node.get_name()),
            "params" => &params,
            "fields" => &refs,
            "clampFields" => &node.read_property("clamp_fields"),
            "color" => &color,
        })
    }

    fn build_explicit_points(source: &VarArray) -> Result<VarArray, ScriptValueError> {
        let mut points = VarArray::new();
        for item in source.iter_shared() {
            if item.get_type() != VariantType::DICTIONARY {
                continue;
            }
            let item = item.to_script_dictionary()?;
            let x = item.resolve_entry("x", 0.0).to_script_float()?;
            let y = item.resolve_entry("y", 0.0).to_script_float()?;
            let interpolation = item.resolve_entry("interpolation", "bezier").stringify();
            let mut point = vdict! { "x" => x, "y" => y, "interpolation" => &interpolation };
            for key in ["tangentIn", "tangentOut"] {
                let Some(pair) = item.get(key) else {
                    continue;
                };
                let pair = pair.to_script_array()?;
                let first = pair.read_element(0)?.to_script_float()?;
                let second = pair.read_element(1)?.to_script_float()?;
                point.set(key, &varray![first, second]);
            }
            points.push(&point);
        }
        Ok(points)
    }

    fn build_curve_points(curve: &Gd<Curve>) -> VarArray {
        let mut points = VarArray::new();
        let count = curve.get_point_count();
        for index in 0..count {
            let position = curve.get_point_position(index);
            let x = f64::from(position.x);
            let mut point = vdict! { "x" => x, "y" => f64::from(position.y) };
            let is_linear_out = curve.get_point_right_mode(index) == TangentMode::LINEAR;
            let interpolation = if is_linear_out { "linear" } else { "bezier" };
            point.set("interpolation", interpolation);
            if index + 1 < count && !is_linear_out {
                let next_x = f64::from(curve.get_point_position(index + 1).x);
                let dx = (next_x - x) / 3.0;
                let tangent = f64::from(curve.get_point_right_tangent(index)) * dx;
                point.set("tangentOut", &varray![dx, tangent]);
            }
            if index > 0 && curve.get_point_left_mode(index) != TangentMode::LINEAR {
                let previous_x = f64::from(curve.get_point_position(index - 1).x);
                let dx = -(x - previous_x) / 3.0;
                let tangent = f64::from(curve.get_point_left_tangent(index)) * dx;
                point.set("tangentIn", &varray![dx, tangent]);
            }
            points.push(&point);
        }
        points
    }

    fn build_remap(remap: &Gd<Object>) -> Result<VarDictionary, ScriptValueError> {
        let mut remap_out = vdict! {
            "enabled" => &remap.read_property("enabled"),
            "strength" => &remap.read_property("strength"),
            "invert" => &remap.read_property("invert"),
            "innerOffset" => &remap.read_property("innerOffset"),
            "min" => &remap.read_property("min"),
            "max" => &remap.read_property("max"),
            "minMaxMode" => &remap.read_property("minMaxMode"),
            "clampMin" => &remap.read_property("clampMin"),
            "clampMax" => &remap.read_property("clampMax"),
            "multiplier" => &remap.read_property("multiplier"),
            "contour" => &vdict! { "mode" => "none" },
        };
        let contour_points = remap.read_property("contour_points").to_script_array()?;
        let contour = remap.read_property("contour").try_to::<Gd<Curve>>().ok();
        let points = if !contour_points.is_empty() {
            Some(Self::build_explicit_points(&contour_points)?)
        } else {
            contour
                .filter(|curve| curve.get_point_count() > 0)
                .map(|curve| Self::build_curve_points(&curve))
        };
        if let Some(points) = points {
            let curve = vdict! { "points" => &points };
            remap_out.set("contour", &vdict! { "mode" => "curve", "curve" => &curve });
        }
        Ok(remap_out)
    }

    fn build_field(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
    ) -> Result<VarDictionary, ScriptValueError> {
        let mut shape = Self::read_nested_section(node, None, "shape")?;
        shape.set("type", &node.read_property("shape_type"));
        let remap = match node.read_property("remap").to_object() {
            Some(remap) => remap,
            None => create_global_instance("SKRemap")?,
        };
        let remap_out = Self::build_remap(&remap)?;
        let color_remap = vdict! {
            "mode" => "none",
            "color" => &varray![1, 1, 1],
            "gradient" => &vdict! {
                "stops" => &varray![
                    &vdict! { "position" => 0, "color" => &varray![0, 0, 0] },
                    &vdict! { "position" => 1, "color" => &varray![1, 1, 1] },
                ],
                "interpolation" => "smooth",
            },
        };
        let direction = vdict! { "length" => "useValue", "scale" => 1, "invert" => false };
        let id = GString::from(&state.borrow().read_id(node.instance_id()));
        let uid = GString::from(&state.borrow().read_uid(node.instance_id()));
        Ok(vdict! {
            "id" => &id,
            "uuid" => &uid,
            "name" => &GString::from(&node.get_name()),
            "shape" => &shape,
            "remap" => &remap_out,
            "clipToShape" => &node.read_property("clip_to_shape"),
            "colorRemap" => &color_remap,
            "direction" => &direction,
        })
    }

    fn build_light(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
    ) -> Result<VarDictionary, ScriptValueError> {
        let id = GString::from(&state.borrow().read_id(node.instance_id()));
        let light_type = node.read_property("lightType");
        let color = Self::call_util(state, "rgb", &[node.read_property("color")])?;
        let mut out = vdict! {
            "id" => &id,
            "name" => &GString::from(&node.get_name()),
            "lightType" => &light_type,
            "color" => &color,
            "intensity" => &node.read_property("intensity"),
        };
        let is_directional = light_type.compare_text("directional")?;
        let cast_shadows = node.read_property("castShadows");
        if cast_shadows.to_script_bool()? != is_directional {
            out.set("castShadows", &cast_shadows);
        }
        if !is_directional {
            out.set("range", &node.read_property("range"));
        }
        if light_type.compare_text("spot")? {
            out.set("innerConeAngle", &node.read_property("innerConeAngle"));
            out.set("outerConeAngle", &node.read_property("outerConeAngle"));
        }
        Ok(out)
    }

    fn build_camera(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
    ) -> Result<VarDictionary, ScriptValueError> {
        let id = GString::from(&state.borrow().read_id(node.instance_id()));
        let fov = node.read_property("fov").to_script_float()?;
        let mut out = vdict! {
            "id" => &id,
            "name" => &GString::from(&node.get_name()),
            "kind" => "perspective",
            "yfov" => deg_to_rad(fov),
            "znear" => &node.read_property("near"),
            "zfar" => &node.read_property("far"),
        };
        if node.is_script_class("SKCamera") {
            let aperture = node.read_property("aperture");
            if !is_equal_approx(aperture.to_script_float()?, 16.0) {
                out.set("aperture", &aperture);
            }
            let focus = Self::resolve_uid_at(state, node, &node.read_property("focusTarget"))?;
            if !focus.is_nil() {
                out.set("focusTarget", &focus);
            }
        }
        Ok(out)
    }

    fn build_deformer(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node3D>,
    ) -> Result<VarDictionary, ScriptValueError> {
        let mut params = Self::read_nested_section(node, None, "params")?;
        params.set("type", "bend");
        let values = node
            .call_script_method("param_values", &[])?
            .to_script_dictionary()?;
        let enabled = values.resolve_entry("params/enabled", true);
        let id = GString::from(&state.borrow().read_id(node.instance_id()));
        let uid = GString::from(&state.borrow().read_uid(node.instance_id()));
        Ok(vdict! {
            "id" => &id,
            "uuid" => &uid,
            "name" => &GString::from(&node.get_name()),
            "enabled" => &enabled,
            "params" => &params,
        })
    }

    fn define_nodes(state: &Rc<RefCell<ExporterState>>) -> Result<(), ScriptValueError> {
        let exported = state.borrow().exported.clone();
        let mut seen = HashMap::new();
        for node in exported {
            let kind = state.borrow().read_kind(node.instance_id());
            let definition = match kind.as_str() {
                "mesh" => {
                    Self::define_mesh(state, &node, &mut seen)?;
                    continue;
                }
                "cloner" | "lsystem" => Self::define_generator(state, &node, &kind)?,
                "effector" => Self::build_effector(state, &node)?,
                "field" => Self::build_field(state, &node)?,
                "light" => Self::build_light(state, &node)?,
                "camera" => Self::build_camera(state, &node)?,
                "deformer" => Self::build_deformer(state, &node)?,
                _ => continue,
            };
            let mut current = state.borrow_mut();
            let list = match kind.as_str() {
                "cloner" | "lsystem" => &mut current.generators,
                "effector" => &mut current.effectors,
                "field" => &mut current.fields,
                "light" => &mut current.lights,
                "camera" => &mut current.cameras,
                _ => &mut current.deformers,
            };
            list.push(&definition);
        }
        Ok(())
    }

    fn define_extra_materials(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
    ) -> Result<(), ScriptValueError> {
        if !scene.is_script_class("SKScene") {
            return Ok(());
        }
        let materials = scene.read_property("materials").to_script_array()?;
        for material in materials.iter_shared() {
            let Some(material) = material.to_object() else {
                continue;
            };
            let id = Self::assign_material_id(state, Some(&material));
            if state.borrow().has_material_manifest(&id.to_string()) {
                continue;
            }
            Self::append_material_manifest(state, &material, &id, &id)?;
        }
        Ok(())
    }

    fn collect_rotated_targets(
        object: &VarDictionary,
        animated: &mut HashSet<String>,
    ) -> Result<(), ScriptValueError> {
        for channel in object
            .read_entry("channels")?
            .to_script_array()?
            .iter_shared()
        {
            let property = channel
                .to_script_dictionary()?
                .read_entry("property")?
                .stringify();
            if property.begins_with("rotation") {
                let target = object.read_entry("target")?.stringify();
                animated.insert(target.trim_prefix("/node/").to_string());
            }
        }
        Ok(())
    }

    fn keep_rotation_orders(
        state: &Rc<RefCell<ExporterState>>,
        timelines: &VarArray,
    ) -> Result<(), ScriptValueError> {
        let mut animated = HashSet::new();
        for timeline in timelines.iter_shared() {
            let keyed = timeline
                .to_script_dictionary()?
                .read_entry("keyedObjects")?;
            for object in keyed.to_script_array()?.iter_shared() {
                Self::collect_rotated_targets(&object.to_script_dictionary()?, &mut animated)?;
            }
        }
        let exported = state.borrow().exported.clone();
        for node in exported {
            let current = state.borrow();
            let Some(record) = current.records.get(&node.instance_id()) else {
                continue;
            };
            if !animated.contains(&record.uid) {
                continue;
            }
            let Some(mut entry) = current.nodes.get(record.index) else {
                continue;
            };
            drop(current);
            if entry.contains_key("rotationOrder") {
                continue;
            }
            let order = Self::call_util(state, "rotation_order", &[node.to_variant()])?;
            if !order.compare_text("xyz")? {
                let repeated = Self::call_util(state, "rotation_order", &[node.to_variant()])?;
                entry.set("rotationOrder", &repeated);
            }
        }
        Ok(())
    }

    fn collect_manifests(
        scene: &Gd<Node3D>,
        property: &str,
        arguments: &[Variant],
    ) -> Result<VarArray, ScriptValueError> {
        let mut manifests = VarArray::new();
        for item in scene
            .read_property(property)
            .to_script_array()?
            .iter_shared()
        {
            let Some(item) = item.to_object() else {
                continue;
            };
            manifests.push(&item.call_script_method("manifest", arguments)?);
        }
        Ok(manifests)
    }

    fn resolve_held_pointer(
        state: &Rc<RefCell<ExporterState>>,
        target: &Gd<Node>,
        held: &Variant,
        graph_id: &Variant,
        resource_name: &GString,
    ) -> Result<GString, ScriptValueError> {
        let target_name = target.get_name();
        if held.is_script_object("SKMaterial") {
            let held_id = held.to_object().map(|held| held.instance_id());
            let material_id = held_id.and_then(|held_id| state.borrow().find_material_id(held_id));
            let Some(material_id) = material_id else {
                let text = format_script_text(
                    "graph node %s: material on %s is not used by any exported mesh",
                    &varray![graph_id, &target_name],
                )?;
                Self::push_warning(state, &text);
                return Ok(GString::new());
            };
            return Ok(GString::from(&format!("/materialOverrides/{material_id}")));
        }
        if held.is_script_object("SKDatablock") {
            let uid = held
                .to_object()
                .map(|held| held.read_property("uid").stringify())
                .unwrap_or_default();
            return Ok(GString::from(&format!("/datablocks/{uid}")));
        }
        let is_field = state.borrow().read_kind(target.instance_id()) == "field";
        if held.is_script_object("SKRemap") && is_field {
            return Ok(GString::from(
                &state.borrow().build_pointer(target.instance_id()),
            ));
        }
        let text = format_script_text(
            "graph node %s: cannot resolve resource '%s' on %s",
            &varray![graph_id, resource_name, &target_name],
        )?;
        Self::push_warning(state, &text);
        Ok(GString::new())
    }

    fn resolve_graph_pointer(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
        graph_node: &Gd<Object>,
    ) -> Result<GString, ScriptValueError> {
        let pointer = graph_node.read_property("pointer").stringify();
        if !pointer.is_empty() {
            return Ok(pointer);
        }
        let graph_id = graph_node.read_property("id");
        let target_path = graph_node.read_property("target");
        let target = if target_path.stringify() == "." {
            Some(scene.clone().upcast::<Node>())
        } else {
            let path = target_path.try_to_relaxed::<NodePath>().unwrap_or_default();
            scene.get_node_or_null(&path)
        };
        let Some(target) = target else {
            let text = format_script_text(
                "graph node %s: target %s does not resolve",
                &varray![&graph_id, &target_path],
            )?;
            Self::push_warning(state, &text);
            return Ok(GString::new());
        };
        let resource_name = graph_node.read_property("target_resource").stringify();
        if resource_name.is_empty() {
            let pointer = GString::from(&state.borrow().build_pointer(target.instance_id()));
            if pointer.is_empty() {
                let text = format_script_text(
                    "graph node %s: target %s is not an exported node",
                    &varray![&graph_id, &target_path],
                )?;
                Self::push_warning(state, &text);
            }
            return Ok(pointer);
        }
        let held = target.read_property(&resource_name.to_string());
        let is_scene = target.instance_id() == scene.instance_id();
        if is_scene && resource_name == "render" {
            return Ok(GString::from("/render_settings"));
        }
        Self::resolve_held_pointer(state, &target, &held, &graph_id, &resource_name)
    }

    fn build_graph_pointer_callable(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
    ) -> Callable {
        let state = Rc::clone(state);
        let scene = scene.clone();
        Callable::from_fn("graph_pointer", move |arguments: &[&Variant]| {
            let graph_node = arguments
                .first()
                .and_then(|graph_node| graph_node.to_object());
            let Some(graph_node) = graph_node else {
                godot_error!("SKExporter._graph_pointer: expected SKGraphNode");
                return GString::new();
            };
            Self::resolve_graph_pointer(&state, &scene, &graph_node).unwrap_or_else(|error| {
                godot_error!("SKExporter._graph_pointer: {error}");
                GString::new()
            })
        })
    }

    fn collect_graph_nodes(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
        graph: &Gd<Object>,
    ) -> Result<VarDictionary, ScriptValueError> {
        let mut binding_nodes = VarDictionary::new();
        for node in graph
            .read_property("nodes")
            .to_script_array()?
            .iter_shared()
        {
            let Some(node) = node.to_object() else {
                continue;
            };
            let id = node.read_property("id");
            if id.compare_text("")? {
                continue;
            }
            let resolve_target = Self::build_graph_pointer_callable(state, scene);
            let arguments = [resolve_target.to_variant()];
            let manifest = node.call_script_method("manifest_node", &arguments)?;
            binding_nodes.set(&id, &manifest);
        }
        Ok(binding_nodes)
    }

    fn collect_scene_parts(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
        clip_ids: &VarDictionary,
    ) -> Result<ManifestSceneParts, ScriptValueError> {
        let mut parts = ManifestSceneParts {
            bindings: VarArray::new(),
            events: VarArray::new(),
            layers: VarArray::new(),
            graph: VarDictionary::new(),
            environments: VarArray::new(),
            render_settings: VarDictionary::new(),
            camera_id: GString::new(),
        };
        if !scene.is_script_class("SKScene") {
            return Ok(parts);
        }
        parts.bindings = Self::collect_manifests(scene, "bindings", &[])?;
        parts.events = Self::collect_manifests(scene, "events", &[])?;
        parts.layers = Self::collect_manifests(scene, "state_machine", &[clip_ids.to_variant()])?;
        if let Some(graph) = scene.read_property("bindings_graph").to_object() {
            let nodes = Self::collect_graph_nodes(state, scene, &graph)?;
            parts.graph = vdict! { "nodes" => &nodes };
        }
        let environment = match scene.read_property("environment").to_object() {
            Some(environment) => environment,
            None => create_global_instance("SKEnvironment")?,
        };
        let copies = state.borrow().copies.clone();
        parts.environments = environment
            .call_script_method("manifest", &[copies.to_variant()])?
            .to_script_array()?;
        let render = match scene.read_property("render").to_object() {
            Some(render) => render,
            None => create_global_instance("SKRenderSettings")?,
        };
        parts.render_settings = render
            .call_script_method("manifest", &[])?
            .to_script_dictionary()?;
        let camera_path = scene
            .read_property("active_camera")
            .try_to_relaxed::<NodePath>()
            .unwrap_or_default();
        if let Some(camera) = scene.get_node_or_null(&camera_path) {
            let current = state.borrow();
            if current.has_id(camera.instance_id()) {
                parts.camera_id = GString::from(&current.read_id(camera.instance_id()));
            }
        }
        Ok(parts)
    }

    fn build_texture_sources(
        state: &Rc<RefCell<ExporterState>>,
    ) -> Result<VarArray, ScriptValueError> {
        let images = state.borrow().images.clone();
        let mut sources = VarArray::new();
        for (index, texture) in images.iter().enumerate() {
            let resource_path = texture.get_path();
            let mut base = if resource_path.is_empty() {
                GString::new()
            } else {
                resource_path.get_file().get_basename()
            };
            if base.is_empty() {
                base = GString::from("texture");
            }
            let safe_base = Self::call_util(state, "id_safe", &[base.to_variant()])?.stringify();
            let uri = GString::from(&format!("assets/textures/{safe_base}_{index}.png"));
            sources.push(&vdict! { "uri" => &uri, "mimeType" => "image/png" });
        }
        Ok(sources)
    }

    fn build_texture_entries(state: &Rc<RefCell<ExporterState>>) -> VarArray {
        let count = state.borrow().images.len();
        let mut entries = VarArray::new();
        for index in 0..count {
            entries.push(&vdict! { "source" => index as i64, "sampler" => 0 });
        }
        entries
    }

    fn build_scene_section(parts: &ManifestSceneParts) -> VarDictionary {
        let state_machine = vdict! {
            "id" => "main",
            "name" => "Main",
            "states" => &VarArray::new(),
            "transitions" => &VarArray::new(),
            "initialStateId" => "entry",
            "layers" => &parts.layers,
        };
        vdict! {
            "stateMachines" => &varray![&state_machine],
            "environments" => &parts.environments,
        }
    }

    fn build_manifest(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
    ) -> Result<VarDictionary, ScriptValueError> {
        let player = Self::find_player(scene);
        let mut clip_ids = state.borrow().clip_ids.clone();
        let mut durations = state.borrow().durations.clone();
        let timelines = SkTimelines::build_timelines(state, &mut clip_ids, &mut durations, player)?;
        Self::keep_rotation_orders(state, &timelines)?;
        let parts = Self::collect_scene_parts(state, scene, &clip_ids)?;
        let texture_sources = Self::build_texture_sources(state)?;
        let texture_entries = Self::build_texture_entries(state);
        let scene_name = GString::from(&scene.get_name());
        let manifest_seed = format!("scene/{scene_name}");
        let manifest_id = Self::call_util(state, "uuid_from", &[manifest_seed.to_variant()])?;
        let current = state.borrow();
        let mut camera_id = parts.camera_id.clone();
        if camera_id.is_empty() && !current.cameras.is_empty() {
            let first = current.cameras.get(0).unwrap_or_default();
            camera_id = first.resolve_entry("id", "").stringify();
        }
        let scene_section = Self::build_scene_section(&parts);
        let mut manifest = vdict! {
            "manifestVersion" => Self::MANIFEST_VERSION,
            "id" => &manifest_id,
            "name" => &scene_name,
            "bindings" => &parts.bindings,
            "dataBindings" => &VarArray::new(),
            "events" => &parts.events,
            "scene" => &scene_section,
            "timelines" => &timelines,
            "materialOverrides" => &current.materials,
            "images" => &texture_sources,
            "textures" => &texture_entries,
            "lights" => &current.lights,
            "nodes" => &current.nodes,
            "cameras" => &current.cameras,
            "datablocks" => &current.datablocks,
            "generators" => &current.generators,
            "effectors" => &current.effectors,
            "fields" => &current.fields,
            "deformers" => &current.deformers,
            "activeCamera" => &camera_id,
            "renderSettings" => &parts.render_settings,
            "projectSettings" => &VarDictionary::new(),
            "meta" => &VarDictionary::new(),
            "bakedClips" => &VarArray::new(),
            "samplers" => &VarArray::new(),
            "listeners" => &VarArray::new(),
            "scenekitRuntimeVersion" => "0.78.0",
        };
        if !parts.graph.is_empty() {
            manifest.set("bindingsGraph", &parts.graph);
        }
        Ok(manifest)
    }

    fn scrub_manifest(
        state: &Rc<RefCell<ExporterState>>,
        manifest: &mut VarDictionary,
        clip_name: &GString,
    ) -> Result<(), ScriptValueError> {
        let clip_ids = state.borrow().clip_ids.clone();
        let clip_id = clip_ids
            .resolve_entry(&clip_name.to_string(), "")
            .stringify();
        if clip_id.is_empty() {
            return Ok(());
        }
        let mut bindings = manifest.read_entry("bindings")?.to_script_array()?;
        let binding_uuid = Self::call_util(state, "uuid_from", &["binding/__scrub".to_variant()])?;
        bindings.push(&vdict! {
            "id" => "__scrub",
            "uuid" => &binding_uuid,
            "kind" => "number",
            "default" => &vdict! { "kind" => "number", "value" => 0.0 },
            "options" => &VarArray::new(),
        });
        let state_uuid = Self::call_util(state, "uuid_from", &["state/__scrub".to_variant()])?;
        let time_source = vdict! {
            "kind" => "expression",
            "ast" => "clamp(bindings.__scrub, 0, 1)",
        };
        let scrub_state = vdict! {
            "id" => "scrub",
            "uuid" => &state_uuid,
            "name" => "scrub",
            "clipRef" => &clip_id,
            "speed" => 1.0,
            "loopMode" => "oneShot",
            "propertyValues" => &VarDictionary::new(),
            "timeSource" => &time_source,
        };
        let layer = vdict! {
            "id" => "__scrub",
            "name" => "__scrub",
            "states" => &varray![&scrub_state],
            "transitions" => &VarArray::new(),
            "initialStateId" => "scrub",
            "weight" => 1.0,
            "blendMode" => "override",
            "rules" => &VarArray::new(),
        };
        let state_machine = vdict! {
            "id" => "main",
            "name" => "Main",
            "states" => &VarArray::new(),
            "transitions" => &VarArray::new(),
            "initialStateId" => "entry",
            "layers" => &varray![&layer],
        };
        let mut scene_section = manifest.read_entry("scene")?.to_script_dictionary()?;
        scene_section.set("stateMachines", &varray![&state_machine]);
        Ok(())
    }

    fn audit_built_scene(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
    ) -> Result<VarDictionary, ScriptValueError> {
        if !scene.is_script_class("SKScene") {
            return Ok(VarDictionary::new());
        }
        let audit = SkPerfAudit::audit_scene(Some(scene.clone().upcast::<Node>()));
        let findings = audit.resolve_entry("findings", VarArray::new());
        for entry in findings.to_script_array()?.iter_shared() {
            let entry = entry.to_script_dictionary()?;
            let severity = entry.resolve_entry("severity", "LOW").stringify();
            if severity == "HIGH" || severity == "MED" {
                let text = SkPerfAudit::format_warning(entry.upcast_any_dictionary());
                Self::push_warning(state, &text);
            }
        }
        Ok(audit)
    }

    fn build_scene(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
        scrub_clip: &GString,
    ) -> Result<VarDictionary, ScriptValueError> {
        state.borrow_mut().root = Some(scene.clone());
        Self::check_rest_state(state, scene)?;
        Self::walk(state, &scene.clone().upcast::<Node>(), None)?;
        Self::define_nodes(state)?;
        Self::define_extra_materials(state, scene)?;
        let mut manifest = Self::build_manifest(state, scene)?;
        if !scrub_clip.is_empty() {
            Self::scrub_manifest(state, &mut manifest, scrub_clip)?;
        }
        let audit = Self::audit_built_scene(state, scene)?;
        let current = state.borrow();
        let images: VarArray = current.images.iter().map(ToGodot::to_variant).collect();
        Ok(vdict! {
            "manifest" => &manifest,
            "images" => &images,
            "meshes" => &current.meshes,
            "files" => &current.files,
            "copies" => &current.copies,
            "warnings" => &current.warnings,
            "audit" => &audit,
            "clip_ids" => &current.clip_ids,
            "clip_durations" => &current.durations,
        })
    }

    fn write_image_file(
        state: &Rc<RefCell<ExporterState>>,
        built: &VarDictionary,
        dir: &GString,
        index: i64,
    ) -> Result<(), ScriptValueError> {
        let Ok(position) = usize::try_from(index) else {
            return Err(ScriptValueError::Index { index: 0, size: 0 });
        };
        let manifest = built.read_entry("manifest")?.to_script_dictionary()?;
        let texture_variant = built
            .read_entry("images")?
            .to_script_array()?
            .read_element(position)?;
        let Ok(texture) = texture_variant.try_to::<Gd<Texture2D>>() else {
            return Err(ScriptValueError::Convert {
                expected: "Texture2D",
                found: texture_variant.get_type(),
            });
        };
        let image_entry = manifest
            .read_entry("images")?
            .to_script_array()?
            .read_element(position)?
            .to_script_dictionary()?;
        let uri = image_entry.read_entry("uri")?.stringify();
        let path = GString::from(&format!("{dir}/{uri}"));
        DirAccess::make_dir_recursive_absolute(&path.get_base_dir());
        let Some(mut image) = texture.get_image() else {
            let text = GString::from(&format!("texture {index} has no image data"));
            Self::push_warning(state, &text);
            return Ok(());
        };
        if image.is_compressed() {
            image.decompress();
        }
        image.save_png(&path);
        Ok(())
    }

    fn write_built_image(
        state: &Rc<RefCell<ExporterState>>,
        built: &VarDictionary,
        dir: &GString,
        index: i64,
    ) {
        if let Err(error) = Self::write_image_file(state, built, dir, index) {
            godot_error!("SKExporter.write_image: {error}");
        }
    }

    fn write_built_files(built: &VarDictionary, dir: &GString) -> Result<bool, ScriptValueError> {
        let mut is_ok = true;
        DirAccess::make_dir_recursive_absolute(dir);
        let files = built.read_entry("files")?.to_script_dictionary()?;
        for (relative, content) in files.iter_shared() {
            let path = GString::from(&format!("{dir}/{}", relative.stringify()));
            DirAccess::make_dir_recursive_absolute(&path.get_base_dir());
            let Some(mut file) = FileAccess::open(&path, ModeFlags::WRITE) else {
                is_ok = false;
                continue;
            };
            let Ok(buffer) = content.try_to::<PackedByteArray>() else {
                return Err(ScriptValueError::Convert {
                    expected: "PackedByteArray",
                    found: content.get_type(),
                });
            };
            file.store_buffer(&buffer);
        }
        let copies = built.read_entry("copies")?.to_script_dictionary()?;
        for (relative, source) in copies.iter_shared() {
            let path = GString::from(&format!("{dir}/{}", relative.stringify()));
            DirAccess::make_dir_recursive_absolute(&path.get_base_dir());
            let global = ProjectSettings::singleton().globalize_path(&source.stringify());
            DirAccess::copy_absolute(&global, &path);
        }
        let manifest_path = GString::from(&format!("{dir}/manifest.json"));
        DirAccess::remove_absolute(&GString::from(&format!("{dir}/packed/manifest.json")));
        let Some(mut out) = FileAccess::open(&manifest_path, ModeFlags::WRITE) else {
            return Ok(false);
        };
        let manifest = built.read_entry("manifest")?;
        out.store_string(&Json::stringify_ex(&manifest).indent("\t").done());
        out.close();
        Ok(is_ok)
    }

    fn run_tool(name: &GString, arguments: &PackedStringArray) -> VarDictionary {
        let resolved = Self::resolve_tool(name.clone());
        if !resolved.resolve_entry("ok", false).booleanize() {
            return vdict! { "code" => -1, "output" => &resolved.resolve_entry("error", "") };
        }
        let path = resolved.resolve_entry("path", "").stringify();
        let lines = VarArray::new();
        let code = Os::singleton()
            .execute_ex(&path, arguments)
            .output(&lines)
            .read_stderr(true)
            .done();
        let output: Vec<String> = lines
            .iter_shared()
            .map(|line| line.stringify().to_string())
            .collect();
        let output = GString::from(&output.join("\n"));
        vdict! { "code" => i64::from(code), "output" => &output }
    }

    fn write_built(
        state: &Rc<RefCell<ExporterState>>,
        built: &VarDictionary,
        dir: &GString,
        run_matgen: bool,
        bundle_path: &GString,
    ) -> Result<VarDictionary, ScriptValueError> {
        let mut report = vdict! {
            "ok" => true,
            "matgen" => &VarDictionary::new(),
            "matgen_mobile" => &VarDictionary::new(),
            "pack" => &VarDictionary::new(),
        };
        DirAccess::make_dir_recursive_absolute(dir);
        let manifest = built.read_entry("manifest")?.to_script_dictionary()?;
        let image_count = manifest.read_entry("images")?.to_script_array()?.len();
        for index in 0..image_count {
            Self::write_built_image(state, built, dir, index as i64);
        }
        if !Self::write_built_files(built, dir)? {
            report.set("ok", false);
            return Ok(report);
        }
        if !run_matgen {
            return Ok(report);
        }
        for step in Self::tool_steps(dir.clone(), bundle_path.clone()).iter_shared() {
            let key = step.read_entry("key")?.stringify();
            let tool = step.read_entry("tool")?.stringify();
            let arguments = step
                .read_entry("args")?
                .try_to::<PackedStringArray>()
                .map_err(|_| ScriptValueError::Convert {
                    expected: "PackedStringArray",
                    found: VariantType::NIL,
                })?;
            let result = Self::run_tool(&tool, &arguments);
            report.set(&key, &result);
            if result.resolve_entry("code", 1).to_script_int()? != 0 {
                report.set("ok", false);
                return Ok(report);
            }
        }
        Ok(report)
    }

    fn remove_dir_recursive(path: &GString) {
        let Some(mut dir) = DirAccess::open(path) else {
            return;
        };
        dir.set_include_hidden(true);
        dir.list_dir_begin();
        let mut name = dir.get_next();
        while !name.is_empty() {
            if name != "." && name != ".." {
                let child = path.path_join(&name);
                if dir.current_is_dir() {
                    Self::remove_dir_recursive(&child);
                } else {
                    DirAccess::remove_absolute(&child);
                }
            }
            name = dir.get_next();
        }
        dir.list_dir_end();
        DirAccess::remove_absolute(path);
    }

    fn export_built_scene(
        state: &Rc<RefCell<ExporterState>>,
        scene: &Gd<Node3D>,
        plan: &VarDictionary,
        run_matgen: bool,
    ) -> Result<VarDictionary, ScriptValueError> {
        let built = Self::build_scene(state, scene, &GString::new())?;
        let work_dir = plan.read_entry("work_dir")?.stringify();
        let bundle_path = plan.read_entry("bundle_path")?.stringify();
        let mut report = Self::write_built(state, &built, &work_dir, run_matgen, &bundle_path)?;
        if plan.resolve_entry("is_bundle_target", false).booleanize() {
            Self::remove_dir_recursive(&work_dir);
        }
        report.set("dir", &plan.read_entry("dir")?.stringify());
        let is_ok = report.resolve_entry("ok", false).booleanize();
        let bundle = if run_matgen && is_ok {
            bundle_path
        } else {
            GString::new()
        };
        report.set("bundle", &bundle);
        report.set("warnings", &state.borrow().warnings.clone());
        report.set("audit", &built.resolve_entry("audit", VarDictionary::new()));
        Ok(report)
    }
}

#[godot_api]
impl IRefCounted for SkExporter {
    fn init(_base: Base<RefCounted>) -> Self {
        Self {
            warnings: PhantomVar::default(),
            state: Rc::new(RefCell::new(Self::build_initial_state())),
        }
    }
}
