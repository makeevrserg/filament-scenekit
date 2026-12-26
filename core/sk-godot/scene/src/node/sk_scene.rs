use crate::godot::{HudSceneView, SceneBlockWarnings};
use crate::util::build_hidden_material_property;
use godot::builtin::{
    AnyArray, Array, GString, NodePath, PackedStringArray, StringName, VarDictionary, Variant,
    VariantType, vdict,
};
use godot::classes::node::InternalMode;
use godot::classes::{
    AnimationPlayer, ClassDb, DisplayServer, Engine, INode3D, Node, Node3D, RefCounted, Time,
};
use godot::global::is_equal_approx;
use godot::meta::ToGodot;
use godot::obj::{Base, Gd, InstanceId, NewAlloc, NewGd, Singleton, WithBaseField};
use godot::register::info::PropertyInfo;
use godot::register::{GodotClass, godot_api};
use godot::signal::ConnectHandle;
use sk_godot_audit::model::AuditedScene;
use sk_godot_audit::object::SkPerfAudit;
use sk_godot_binding::resource::{SkBinding, SkEvent};
use sk_godot_binding::util::seed_binding_values;
use sk_godot_block::model::BlockNode;
use sk_godot_block::util::{BlockClassExt, classify_block_node};
use sk_godot_environment::resource::{SkEnvironment, SkRenderSettings};
use sk_godot_export::model::SceneContent;
use sk_godot_export::object::{SkExportJob, SkExporter};
use sk_godot_filament::di::FilamentModule;
use sk_godot_filament::model::{FilamentStartError, RendererStatus};
use sk_godot_filament::object::FilamentPreview;
use sk_godot_filament::util::format_renderer_status;
use sk_godot_graph::resource::SkGraph;
use sk_godot_hud::node::SkPreviewHud;
use sk_godot_manifest::object::SkManifestBuilder;
use sk_godot_material::resource::SkMaterial;
use sk_godot_scriptvalue::util::{GdExt, VariantExt};
use sk_godot_statemachine::resource::SkLayer;
use std::collections::{HashMap, HashSet};
use std::ops::Mul;
use std::rc::Rc;
use std::time::Duration;

const DEBOUNCE_LIMIT: Duration = Duration::from_millis(250);
const MATERIAL_PREFIX: &str = "material_";
const MATERIAL_NAME_PREFIX: &str = "material/";
const GODOT_RENDERER: &str = "godot";
const FILAMENT_RENDERER: &str = "filament";

#[derive(GodotClass)]
#[class(tool, init, base = Node3D, rename = SKScene)]
pub struct SkScene {
    base: Base<Node3D>,
    #[export(node_path = ("AnimationPlayer"))]
    animation_player: NodePath,
    #[export(node_path = ("Camera3D"))]
    active_camera: NodePath,
    #[export]
    #[var(set = set_bindings)]
    pub(crate) bindings: Array<Option<Gd<SkBinding>>>,
    #[export]
    #[var(set = set_events)]
    events: Array<Option<Gd<SkEvent>>>,
    #[export]
    #[var(set = set_state_machine)]
    state_machine: Array<Option<Gd<SkLayer>>>,
    #[export]
    #[var(set = set_bindings_graph)]
    bindings_graph: Option<Gd<SkGraph>>,
    #[export]
    #[var(set = set_render)]
    render: Option<Gd<SkRenderSettings>>,
    #[export]
    #[var(set = set_environment)]
    environment: Option<Gd<SkEnvironment>>,
    #[export]
    #[var(set = set_materials)]
    materials: Array<Option<Gd<SkMaterial>>>,
    #[export_group(name = "Preview")]
    #[export]
    #[var(set = set_preview_enabled)]
    #[init(val = true)]
    preview_enabled: bool,
    #[export]
    #[init(val = true)]
    run_preview_hud: bool,
    #[export]
    #[var(hint = ENUM, hint_string = "state_machine,animation", set = set_preview_mode)]
    #[init(val = GString::from("state_machine"))]
    preview_mode: GString,
    #[export]
    #[var(hint = ENUM, hint_string = "godot,filament", set = set_preview_renderer)]
    #[init(val = GString::from(GODOT_RENDERER))]
    pub(crate) preview_renderer: GString,
    #[export]
    pub(crate) playing: bool,
    #[export]
    preview_clip: GString,
    #[export(range = (0.0, 3600.0, 0.01, or_greater))]
    preview_time: f64,
    #[export(range = (0.0, 8.0, 0.01, or_greater))]
    #[init(val = 1.0)]
    pub(crate) preview_speed: f64,
    #[var]
    last_warnings: PackedStringArray,
    #[var]
    last_audit: VarDictionary,
    #[var]
    pub(crate) preview_values: VarDictionary,
    #[var]
    force_preview: bool,
    #[var(no_set)]
    pub(crate) renderer_status: GString,
    filament: Option<FilamentPreview>,
    is_renderer_changed: bool,
    is_viewport_taken: bool,
    built: VarDictionary,
    pub(crate) preview: Option<Gd<RefCounted>>,
    runtime_hud: Option<Gd<Node>>,
    #[init(val = true)]
    dirty: bool,
    dirty_at: Duration,
    #[init(val = -1.0)]
    scrub_at: f64,
    scrub_clip: GString,
    tree_links: Vec<ConnectHandle>,
    adopted: HashMap<InstanceId, Option<ConnectHandle>>,
}

impl SkScene {
    pub fn nearest(node: &Gd<Node>) -> Option<Gd<Self>> {
        let mut parent = node.get_parent();
        while let Some(current) = parent {
            match current.try_cast::<Self>() {
                Ok(scene) => return Some(scene),
                Err(current) => parent = current.get_parent(),
            }
        }
        None
    }

    fn cached_entry(&self, node: &Gd<Node>) -> Option<Variant> {
        let by_node = self
            .last_audit
            .get("by_node")
            .and_then(|value| value.try_to::<VarDictionary>().ok())?;
        Some(
            by_node
                .get(&node.to_variant())
                .unwrap_or_else(|| Array::<Variant>::new().to_variant()),
        )
    }

    pub(crate) fn cached_findings(&self, node: &Gd<Node>) -> Option<AnyArray> {
        self.cached_entry(node)
            .filter(|entry| entry.get_type() == VariantType::ARRAY)
            .and_then(|entry| entry.try_to::<AnyArray>().ok())
    }

    fn announce_dirty(&mut self) {
        self.dirty = true;
        self.dirty_at = Duration::from_millis(Time::singleton().get_ticks_msec());
        self.last_audit = VarDictionary::new();
        let is_inside = self.base().is_inside_tree();
        if is_inside && Engine::singleton().is_editor_hint() && !self.preview_enabled {
            self.base_mut().update_configuration_warnings();
        }
    }

    fn on_block_changed(&mut self) {
        self.announce_dirty();
    }

    fn adopt_block(this: &Gd<Self>, node: &Gd<Node>) {
        let Some(mut block) = classify_block_node(node) else {
            return;
        };
        let is_nearest = Self::nearest(node).is_some_and(|scene| scene.instance_id() == this.instance_id());
        if !is_nearest {
            return;
        }
        let link = match &block {
            BlockNode::Mesh(mesh) => Some(mesh.signals().block_changed().connect_other(this, Self::on_block_changed)),
            BlockNode::Cloner(cloner) => Some(cloner.signals().block_changed().connect_other(this, Self::on_block_changed)),
            BlockNode::Light(light) => Some(light.signals().block_changed().connect_other(this, Self::on_block_changed)),
            BlockNode::Field(field) => Some(field.signals().block_changed().connect_other(this, Self::on_block_changed)),
            BlockNode::Deformer(deformer) => Some(deformer.signals().block_changed().connect_other(this, Self::on_block_changed)),
            BlockNode::Effector(effector) => Some(effector.signals().block_changed().connect_other(this, Self::on_block_changed)),
            BlockNode::LSystem(_) => None,
        };
        block.set_warnings(Some(Rc::new(SceneBlockWarnings { scene: this.clone() })));
        let mut scene = this.clone();
        let previous = scene.bind_mut().adopted.insert(node.instance_id(), link);
        if let Some(previous) = previous.flatten().filter(ConnectHandle::is_connected) {
            previous.disconnect();
        }
    }

    fn release_block(this: &Gd<Self>, node: &Gd<Node>) {
        let Some(mut block) = classify_block_node(node) else {
            return;
        };
        let link = this.clone().bind_mut().adopted.remove(&node.instance_id());
        let Some(link) = link else {
            return;
        };
        if let Some(link) = link.filter(ConnectHandle::is_connected) {
            link.disconnect();
        }
        block.set_warnings(None);
    }

    fn link_tree(this: &Gd<Self>) -> Vec<ConnectHandle> {
        let tree = this.upcast_ref::<Node>().get_tree();
        let adopter = this.clone();
        let added = tree
            .signals()
            .node_added()
            .connect(move |node: Gd<Node>| Self::adopt_block(&adopter, &node));
        let releaser = this.clone();
        let removed = tree
            .signals()
            .node_removed()
            .connect(move |node: Gd<Node>| Self::release_block(&releaser, &node));
        vec![added, removed]
    }

    fn unlink_tree(this: &mut Gd<Self>) {
        let (tree_links, adopted) = {
            let mut scene = this.bind_mut();
            (std::mem::take(&mut scene.tree_links), std::mem::take(&mut scene.adopted))
        };
        for link in tree_links.into_iter().chain(adopted.into_values().flatten()) {
            if link.is_connected() {
                link.disconnect();
            }
        }
    }

    fn scene_content(&self) -> SceneContent {
        let mut binding_values = self.preview_values.duplicate_shallow();
        seed_binding_values(&self.bindings, &mut binding_values);
        SceneContent {
            animation_player: self.animation_player.clone(),
            active_camera: self.active_camera.clone(),
            bindings: self.bindings.clone(),
            binding_values,
            events: self.events.clone(),
            layers: self.state_machine.clone(),
            graph: self.bindings_graph.clone(),
            environment: self.environment.clone(),
            render: self.render.clone(),
            materials: self.materials.clone(),
        }
    }

    pub fn content_of(node: &Gd<Node3D>) -> Option<SceneContent> {
        let scene = node.clone().try_cast::<Self>().ok()?;
        let content = scene.bind().scene_content();
        Some(content)
    }

    fn audited_scene(&self) -> AuditedScene {
        AuditedScene {
            node: self.to_gd().upcast::<Node>(),
            environment: self.environment.clone(),
            render: self.render.clone(),
            materials: self.materials.clone(),
            graph: self.bindings_graph.clone(),
        }
    }

    pub fn audited_of(node: &Gd<Node3D>) -> Option<AuditedScene> {
        let scene = node.clone().try_cast::<Self>().ok()?;
        let audited = scene.bind().audited_scene();
        Some(audited)
    }

    fn is_active(&self) -> bool {
        let is_running = Engine::singleton().is_editor_hint() || self.force_preview;
        self.preview_enabled && is_running && self.base().is_inside_tree()
    }

    fn find_player(&self) -> Option<Gd<AnimationPlayer>> {
        if !self.animation_player.is_empty() {
            let node = self.base().get_node_or_null(&self.animation_player);
            if let Some(player) = node.and_then(|node| node.try_cast::<AnimationPlayer>().ok()) {
                return Some(player);
            }
        }
        self.base()
            .get_children()
            .iter_shared()
            .find_map(|child| child.try_cast::<AnimationPlayer>().ok())
    }

    fn resolve_current_clip(&self) -> GString {
        if !self.preview_clip.is_empty() {
            return self.preview_clip.clone();
        }
        let Some(player) = self.find_player() else {
            return GString::new();
        };
        let assigned = player.get_assigned_animation();
        if !assigned.is_empty() {
            return GString::from(&assigned.to_string());
        }
        player
            .get_animation_list()
            .as_slice()
            .iter()
            .find(|clip| clip.to_string() != "RESET")
            .cloned()
            .unwrap_or_default()
    }

    fn resolve_scrub_seconds(&self) -> f64 {
        let player = self.find_player();
        match player {
            Some(player)
                if self.preview_clip.is_empty() && !player.get_assigned_animation().is_empty() =>
            {
                player.get_current_animation_position()
            }
            _ => self.preview_time,
        }
    }

    fn find_material(&self, key: &str) -> Option<Gd<SkMaterial>> {
        if let Some(rest) = key.strip_prefix(MATERIAL_PREFIX) {
            let index = rest.parse::<usize>().ok()?;
            return self.materials.get(index).flatten();
        }
        let wanted = key.strip_prefix(MATERIAL_NAME_PREFIX)?;
        self.materials.iter_shared().flatten().find(|material| {
            material
                .upcast_ref::<godot::classes::Resource>()
                .get_name()
                .to_string()
                == wanted
        })
    }

    fn build_material_properties(&self) -> Vec<PropertyInfo> {
        let mut out = Vec::new();
        for (index, material) in self.materials.iter_shared().enumerate() {
            let Some(material) = material else {
                continue;
            };
            out.push(build_hidden_material_property(&format!(
                "{MATERIAL_PREFIX}{index}"
            )));
            let name = material.upcast_ref::<godot::classes::Resource>().get_name();
            if !name.is_empty() {
                out.push(build_hidden_material_property(&format!(
                    "{MATERIAL_NAME_PREFIX}{name}"
                )));
            }
        }
        out
    }

    fn collect_nodes(this: &Gd<Self>) -> Vec<Gd<Node>> {
        let mut stack: Vec<Gd<Node>> = vec![this.clone().upcast::<Node>()];
        let mut visited = Vec::new();
        while let Some(node) = stack.pop() {
            stack.extend(node.get_children().iter_shared());
            visited.push(node);
        }
        visited
    }

    fn fix_uids(this: &Gd<Self>) {
        let mut seen: HashSet<String> = HashSet::new();
        for mut node in Self::collect_nodes(this) {
            if !node.is_sk_block() && !node.is_sk_class("SKCamera") {
                continue;
            }
            node.call("ensure_uid", &[]);
            let mut uid = node.get("uid").stringify().to_string();
            if seen.contains(&uid) {
                uid = SkManifestBuilder::new_uuid().to_string();
                node.set("uid", &GString::from(&uid).to_variant());
            }
            seen.insert(uid);
        }
    }

    fn refresh_warnings(this: &Gd<Self>) {
        let base = this.clone().upcast::<Node>();
        if !base.is_inside_tree() || !Engine::singleton().is_editor_hint() {
            return;
        }
        for mut node in Self::collect_nodes(this) {
            if node.is_sk_block() || node.instance_id() == base.instance_id() {
                node.update_configuration_warnings();
            }
        }
    }

    fn build_preview_object() -> Option<Gd<RefCounted>> {
        let instance = ClassDb::singleton().instantiate("SKPreview");
        instance.try_to::<Gd<RefCounted>>().ok()
    }

    fn update_renderer_status(this: &mut Gd<Self>, status: String) {
        let status = GString::from(&status);
        if this.bind().renderer_status == status {
            return;
        }
        this.bind_mut().renderer_status = status.clone();
        this.signals().renderer_status_changed().emit(&status);
    }

    fn rebuild_filament(this: &mut Gd<Self>, built: &VarDictionary, values: &VarDictionary) {
        let is_headless = DisplayServer::singleton().get_name() == "headless";
        if is_headless || this.bind().preview_renderer != FILAMENT_RENDERER {
            return;
        }
        let is_active = this.bind().is_active();
        this.bind_mut().is_renderer_changed = !is_active;
        if !is_active {
            return;
        }
        let running = this.bind_mut().filament.take();
        let node = this.clone().upcast::<Node3D>();
        let started = match running {
            Some(filament) => Ok(filament),
            None => FilamentModule::new(&node, SkExportJob::job_scope())
                .map(|module| module.preview),
        };
        let is_viewport_taken = matches!(started, Err(FilamentStartError::ViewportTaken { .. }));
        this.bind_mut().is_viewport_taken = is_viewport_taken;
        match started {
            Ok(mut filament) => {
                filament.rebuild(built, values);
                this.bind_mut().filament = Some(filament);
            }
            Err(error) => {
                let failed = RendererStatus::Failed {
                    reason: error.to_string(),
                };
                Self::update_renderer_status(this, format_renderer_status(&failed));
            }
        }
    }

    fn update_filament(this: &mut Gd<Self>) {
        let Some(mut filament) = this.bind_mut().filament.take() else {
            return;
        };
        filament.update();
        let is_drawing = filament.is_drawing();
        let is_failed = matches!(filament.read_status(), RendererStatus::Failed { .. });
        let status = format_renderer_status(filament.read_status());
        this.bind_mut().filament = (!is_failed).then_some(filament);
        let preview = this.bind().preview.clone();
        if let Some(mut preview) = preview {
            preview.call("set_drawn", &[(!is_drawing).to_variant()]);
        }
        Self::update_renderer_status(this, status);
    }

    fn stop_filament(this: &mut Gd<Self>) {
        let preview = {
            let mut scene = this.bind_mut();
            scene.filament = None;
            scene.preview.clone()
        };
        if let Some(mut preview) = preview {
            preview.call("set_drawn", &[true.to_variant()]);
        }
    }

    fn start_filament(this: &mut Gd<Self>) {
        let (built, values, preview) = {
            let mut scene = this.bind_mut();
            scene.is_renderer_changed = false;
            scene.scrub_at = -1.0;
            (scene.built.clone(), scene.preview_values.clone(), scene.preview.clone())
        };
        Self::rebuild_filament(this, &built, &values);
        if let Some(mut preview) = preview {
            preview.call("restart", &[values.to_variant()]);
        }
    }

    fn rebuild(this: &mut Gd<Self>) -> bool {
        this.bind_mut().dirty = false;
        Self::fix_uids(this);
        let clip = {
            let scene = this.bind();
            if scene.preview_mode.to_string() == "animation" {
                scene.resolve_current_clip()
            } else {
                GString::new()
            }
        };
        this.bind_mut().scrub_clip = clip.clone();
        let content = this.bind().scene_content();
        let built = SkExporter::new_gd().bind().build_content(
            &this.clone().upcast::<Node3D>(),
            Some(content),
            &clip,
        );
        {
            let mut scene = this.bind_mut();
            scene.last_warnings = built
                .get("warnings")
                .and_then(|value| value.try_to::<PackedStringArray>().ok())
                .unwrap_or_default();
            scene.last_audit = built
                .get("audit")
                .and_then(|value| value.try_to::<VarDictionary>().ok())
                .unwrap_or_default();
        }
        Self::refresh_warnings(this);
        let existing = this.bind().preview.clone();
        let Some(mut preview) = existing.or_else(Self::build_preview_object) else {
            return false;
        };
        {
            let mut scene = this.bind_mut();
            scene.preview = Some(preview.clone());
            let scene = &mut *scene;
            seed_binding_values(&scene.bindings, &mut scene.preview_values);
            scene.scrub_at = -1.0;
            scene.built = built.clone();
            scene.is_renderer_changed = false;
        }
        let values = this.bind().preview_values.clone();
        Self::rebuild_filament(this, &built, &values);
        let arguments = [
            this.to_variant(),
            built.to_variant(),
            clip.to_variant(),
            values.to_variant(),
        ];
        preview.call("load_built", &arguments).booleanize()
    }

    fn step_preview(this: &mut Gd<Self>, delta: f64) {
        let preview = this.bind().preview.clone();
        let Some(mut preview) = preview else {
            return;
        };
        if !preview.get("is_ready").booleanize() {
            return;
        }
        let (is_animation, is_playing, speed) = {
            let scene = this.bind();
            (
                scene.preview_mode.to_string() == "animation",
                scene.playing,
                scene.preview_speed,
            )
        };
        if !is_animation {
            if is_playing {
                let step = delta.mul(speed).max(0.0);
                preview.call("step", &[step.to_variant()]);
                if let Some(filament) = &mut this.bind_mut().filament {
                    filament.advance(Duration::try_from_secs_f64(step).unwrap_or_default());
                }
            }
            return;
        }
        let (clip, expected, seconds, last) = {
            let scene = this.bind();
            (
                scene.resolve_current_clip(),
                scene.scrub_clip.clone(),
                scene.resolve_scrub_seconds(),
                scene.scrub_at,
            )
        };
        if clip != expected {
            this.bind_mut().announce_dirty();
        } else if !is_equal_approx(seconds, last) {
            this.bind_mut().scrub_at = seconds;
            preview.call("scrub", &[seconds.to_variant()]);
            let bindings = preview.call("resolve_scrub_bindings", &[seconds.to_variant()]);
            let bindings = bindings.try_to::<VarDictionary>().unwrap_or_default();
            if let Some(filament) = &mut this.bind_mut().filament {
                filament.set_bindings(&bindings);
                filament.advance(Duration::ZERO);
            }
        }
    }

    fn link_hud(this: &Gd<Self>, hud: &Gd<SkPreviewHud>) {
        hud.signals()
            .preview_value_changed()
            .connect_other(this, Self::set_preview_value);
        hud.signals()
            .trigger_fired()
            .connect_other(this, Self::fire_trigger);
        let scene = this.clone();
        hud.signals()
            .restart_requested()
            .connect(move || Self::restart_preview(scene.clone()));
        hud.signals()
            .playing_changed()
            .connect_other(this, |scene: &mut Self, playing: bool| scene.playing = playing);
        hud.signals()
            .speed_changed()
            .connect_other(this, |scene: &mut Self, speed: f64| scene.preview_speed = speed);
        hud.signals()
            .renderer_changed()
            .connect_other(this, Self::set_preview_renderer);
        this.signals()
            .renderer_status_changed()
            .connect_other(hud, SkPreviewHud::on_renderer_status_changed);
    }

    fn attach_runtime_hud(this: &mut Gd<Self>) {
        let wants_hud = {
            let scene = this.bind();
            scene.run_preview_hud && scene.runtime_hud.is_none()
        };
        if !wants_hud {
            return;
        }
        let mut hud = SkPreviewHud::new_alloc();
        hud.set_name("_SKPreviewHud");
        this.add_child_ex(&hud)
            .force_readable_name(false)
            .internal(InternalMode::FRONT)
            .done();
        Self::link_hud(this, &hud);
        let source = Rc::new(HudSceneView { scene: this.clone() });
        hud.bind_mut().show_scene(this.clone().upcast::<Node3D>(), source);
        this.bind_mut().runtime_hud = Some(hud.upcast::<Node>());
    }
}

#[godot_api]
impl SkScene {
    #[func]
    fn mark_dirty(&mut self) {
        self.announce_dirty();
    }

    #[func]
    fn preview_active(&self) -> bool {
        self.is_active()
    }

    #[func(gd_self)]
    fn rebuild_preview(mut this: Gd<Self>) -> bool {
        Self::rebuild(&mut this)
    }

    #[func]
    fn cached_node_warnings(&self, node: Option<Gd<Node>>) -> Variant {
        node.and_then(|node| self.cached_entry(&node))
            .unwrap_or_default()
    }

    #[func(gd_self)]
    fn refresh_configuration_warnings(this: Gd<Self>) {
        Self::refresh_warnings(&this);
    }

    #[func]
    fn preview(&self) -> Option<Gd<RefCounted>> {
        self.preview.clone()
    }

    #[func(gd_self)]
    fn export_now(this: Gd<Self>) -> VarDictionary {
        let content = this.bind().scene_content();
        SkExporter::export_content(Some(this.upcast::<Node3D>()), Some(content), GString::new(), true)
    }

    #[func]
    fn set_preview_value(&mut self, id: GString, value: Variant) {
        self.preview_values.set(&id.to_variant(), &value);
        if let Some(filament) = &mut self.filament {
            filament.set_bindings(&vdict! { &id => &value });
            filament.advance(Duration::ZERO);
        }
        let Some(mut preview) = self.preview.clone() else {
            return;
        };
        preview.call("set_binding", &[id.to_variant(), value]);
        if !self.playing {
            preview.call("step", &[0.0_f64.to_variant()]);
        }
    }

    #[func]
    fn fire_trigger(&mut self, id: GString) {
        if let Some(filament) = &mut self.filament {
            filament.fire_trigger(id.to_string());
            filament.advance(Duration::ZERO);
        }
        let Some(mut preview) = self.preview.clone() else {
            return;
        };
        preview.call("fire", &[id.to_variant()]);
        if !self.playing {
            preview.call("step", &[0.0_f64.to_variant()]);
        }
    }

    #[func(gd_self)]
    fn restart_preview(mut this: Gd<Self>) {
        let preview = {
            let mut scene = this.bind_mut();
            scene.preview_values.clear();
            scene.preview.clone()
        };
        if let Some(mut preview) = preview {
            preview.set("free_camera", &false.to_variant());
        }
        let should_rebuild = !Engine::singleton().is_editor_hint() && this.bind().is_active();
        if should_rebuild {
            Self::rebuild(&mut this);
            return;
        }
        let mut scene = this.bind_mut();
        scene.announce_dirty();
        scene.dirty_at = Duration::ZERO;
    }

    #[func]
    fn set_bindings(&mut self, value: Array<Option<Gd<SkBinding>>>) {
        self.bindings = value;
        self.announce_dirty();
    }

    #[func]
    fn set_events(&mut self, value: Array<Option<Gd<SkEvent>>>) {
        self.events = value;
        self.announce_dirty();
    }

    #[func]
    fn set_state_machine(&mut self, value: Array<Option<Gd<SkLayer>>>) {
        self.state_machine = value;
        self.announce_dirty();
    }

    #[func]
    fn set_bindings_graph(&mut self, value: Option<Gd<SkGraph>>) {
        self.bindings_graph = value;
        self.announce_dirty();
    }

    #[func]
    fn set_render(&mut self, value: Option<Gd<SkRenderSettings>>) {
        self.render = value;
        self.announce_dirty();
    }

    #[func]
    fn set_environment(&mut self, value: Option<Gd<SkEnvironment>>) {
        self.environment = value;
        self.announce_dirty();
    }

    #[func]
    fn set_materials(&mut self, value: Array<Option<Gd<SkMaterial>>>) {
        self.materials = value;
        self.base_mut().notify_property_list_changed();
        self.announce_dirty();
    }

    #[func]
    fn set_preview_enabled(&mut self, value: bool) {
        self.preview_enabled = value;
        if !value {
            self.filament = None;
        }
        if !value && let Some(mut preview) = self.preview.clone() {
            preview.call("clear", &[]);
            preview.call("set_drawn", &[true.to_variant()]);
        }
        self.announce_dirty();
    }

    #[func]
    fn set_preview_mode(&mut self, value: GString) {
        self.preview_mode = value;
        self.announce_dirty();
    }

    #[func]
    fn set_preview_renderer(&mut self, value: GString) {
        self.is_renderer_changed |= self.preview_renderer != value;
        self.preview_renderer = value;
    }

    #[signal]
    fn renderer_status_changed(status: GString);

    #[constant]
    const DEBOUNCE_MS: i64 = 250;
}

#[godot_api]
impl INode3D for SkScene {
    fn enter_tree(&mut self) {
        self.base_mut().add_to_group("sk_scenes");
        self.announce_dirty();
        self.tree_links = Self::link_tree(&self.to_gd());
    }

    #[func(gd_self)]
    fn ready(mut this: Gd<Self>) {
        let is_skipped = {
            let scene = this.bind();
            Engine::singleton().is_editor_hint() || !scene.preview_enabled
        };
        if is_skipped || DisplayServer::singleton().get_name().to_string() == "headless" {
            return;
        }
        {
            let mut scene = this.bind_mut();
            scene.force_preview = true;
            scene.playing = true;
        }
        Self::rebuild(&mut this);
        Self::attach_runtime_hud(&mut this);
    }

    #[func(gd_self)]
    fn exit_tree(mut this: Gd<Self>) {
        Self::unlink_tree(&mut this);
        let (hud, preview) = {
            let mut scene = this.bind_mut();
            scene.filament = None;
            (scene.runtime_hud.take(), scene.preview.take())
        };
        if let Some(mut hud) = hud.filter(Gd::is_instance_valid) {
            hud.queue_free();
        }
        if let Some(mut preview) = preview {
            preview.call("clear", &[]);
        }
    }

    #[func(gd_self)]
    fn process(mut this: Gd<Self>, delta: f64) {
        let (is_active, is_stale) = {
            let scene = this.bind();
            let now = Duration::from_millis(Time::singleton().get_ticks_msec());
            let elapsed = now.saturating_sub(scene.dirty_at);
            (scene.is_active(), scene.dirty && elapsed >= DEBOUNCE_LIMIT)
        };
        let is_filament_wanted = this.bind().preview_renderer == FILAMENT_RENDERER;
        if !is_active || !is_filament_wanted {
            Self::update_renderer_status(&mut this, String::new());
        }
        if !is_active {
            return;
        }
        if is_stale {
            Self::rebuild(&mut this);
        }
        if !is_filament_wanted && this.bind().filament.is_some() {
            Self::stop_filament(&mut this);
        }
        let is_switching = {
            let scene = this.bind();
            let is_ready = !scene.dirty && scene.preview.is_some();
            let node = this.clone().upcast::<Node3D>();
            let is_freed = scene.is_viewport_taken && FilamentPreview::is_viewport_free(&node);
            is_filament_wanted && is_ready && (scene.is_renderer_changed || is_freed)
        };
        if is_switching {
            Self::start_filament(&mut this);
        }
        Self::step_preview(&mut this, delta);
        Self::update_filament(&mut this);
    }

    #[func(gd_self)]
    fn get_configuration_warnings(mut this: Gd<Self>) -> PackedStringArray {
        if this.bind().last_audit.is_empty() {
            let audited = this.bind().audited_scene();
            let audit = SkPerfAudit::audit(&audited);
            this.bind_mut().last_audit = audit;
        }
        let by_node = this
            .bind()
            .last_audit
            .get("by_node")
            .and_then(|value| value.try_to::<VarDictionary>().ok())
            .unwrap_or_default();
        let findings = by_node
            .get(&this.to_variant())
            .unwrap_or_else(|| Array::<Variant>::new().to_variant());
        match findings.to_script_array() {
            Ok(findings) => SkPerfAudit::format_node_warnings(findings.upcast_any_array()),
            Err(_) => PackedStringArray::new(),
        }
    }

    fn on_get(&self, property: StringName) -> Option<Variant> {
        let material = self.find_material(&property.to_string())?;
        Some(material.to_variant())
    }

    fn on_get_property_list(&mut self) -> Vec<PropertyInfo> {
        self.build_material_properties()
    }
}
