use crate::model::{
    LightNode, MeshNode, PreviewMaterial, PreviewModule, PreviewState, PreviewWatch, WatchEntry,
};
use crate::util::{
    collect_hidden_indices, compute_light_energy, compute_transform, has_matrix,
    resolve_background, select_tone_mapper,
};
use godot::builtin::{
    Color, GString, PackedStringArray, Transform3D, VarArray, VarDictionary, Variant, vdict,
};
use godot::classes::camera_3d::KeepAspect;
use godot::classes::environment::{AmbientSource, BgMode, GlowBlendMode};
use godot::classes::light_3d::Param;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::node::InternalMode;
use godot::classes::{
    ArrayMesh, Camera3D, DirectionalLight3D, Engine as GodotEngine, Environment, IRefCounted,
    Json, Light3D, Material, Mesh, MeshInstance3D, MultiMesh, MultiMeshInstance3D, Node, Node3D,
    OmniLight3D, RefCounted, ShaderMaterial, SpotLight3D, WorldEnvironment,
};
use godot::global::{godot_warn, is_equal_approx, rad_to_deg};
use godot::meta::ToGodot;
use godot::obj::{Base, EngineEnum, Gd, NewAlloc, NewGd, Singleton};
use godot::register::property::PhantomVar;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::{ManifestReadExt, read_number_list};
use sk_godot_shader::object::SkMatShader;
use sk_godot_simulation::object::SkCore;
use std::cell::RefCell;
use std::collections::HashSet;
use std::ops::Div;
use std::time::{Duration, Instant};

#[derive(GodotClass)]
#[class(tool, base = RefCounted, rename = SKPreview)]
pub struct SkPreview {
    #[var(get = read_is_ready, no_set)]
    is_ready: PhantomVar<bool>,
    #[var(get = read_free_camera, set = replace_free_camera)]
    free_camera: PhantomVar<bool>,
    #[var(get = read_last_events, no_set)]
    last_events: PhantomVar<PackedStringArray>,
    #[var(get = read_stats, no_set)]
    stats: PhantomVar<VarDictionary>,
    state: RefCell<PreviewState>,
}

impl SkPreview {
    fn build_procedural_mesh(core: &mut Gd<SkCore>, procedural: &VarDictionary) -> Option<Gd<Mesh>> {
        let kind = procedural.read_text("type");
        let arrays = if kind == "sphere" {
            let segments = procedural.read_number("segments", 16.0) as i64;
            core.bind_mut().sphere_mesh(
                procedural.read_number("radius", 0.5),
                segments,
                segments.div(2).max(2),
            )
        } else if kind == "plane" {
            let size = read_number_list(&procedural.read_value_or_nil("size"));
            let segments = read_number_list(&procedural.read_value_or_nil("segments"));
            core.bind_mut().plane_mesh(
                size.first().copied().unwrap_or(1.0),
                size.get(1).copied().unwrap_or(1.0),
                segments.first().copied().unwrap_or(1.0) as i64,
                segments.get(1).copied().unwrap_or(1.0) as i64,
                GString::from(procedural.read_text("orientation").as_str()),
            )
        } else {
            return None;
        };
        if arrays.is_empty() {
            return None;
        }
        let mut data = VarArray::new();
        data.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        data.set(ArrayType::VERTEX.ord() as usize, &arrays.read_value_or_nil("positions"));
        data.set(ArrayType::NORMAL.ord() as usize, &arrays.read_value_or_nil("normals"));
        data.set(ArrayType::TEX_UV.ord() as usize, &arrays.read_value_or_nil("uvs"));
        data.set(ArrayType::INDEX.ord() as usize, &arrays.read_value_or_nil("indices"));
        let mut array_mesh = ArrayMesh::new_gd();
        array_mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &data);
        Some(array_mesh.upcast::<Mesh>())
    }

    fn resolve_mesh(state: &mut PreviewState, uid: &str) -> Option<Gd<Mesh>> {
        if let Some(cached) = state.meshes.get(uid) {
            return cached.clone();
        }
        let entry = state.datablocks.get(uid).cloned().unwrap_or_default();
        let mesh = if entry.has_key("procedural") {
            let mut core = state.core.clone()?;
            Self::build_procedural_mesh(&mut core, &entry.read_section("procedural"))
        } else {
            state
                .built
                .read_section("meshes")
                .get(&GString::from(uid).to_variant())
                .and_then(|mesh| mesh.try_to::<Gd<Mesh>>().ok())
        };
        state.meshes.insert(uid.to_owned(), mesh.clone());
        mesh
    }

    fn register_watches(state: &mut PreviewState, material_id: &str, built: &VarDictionary) {
        let Some(material) = built
            .get("material")
            .and_then(|material| material.try_to::<Gd<ShaderMaterial>>().ok())
        else {
            return;
        };
        let uniforms = built.read_section("uniforms");
        for (property, _) in uniforms.iter_shared() {
            let property = property.stringify().to_string();
            let pointer = format!("/materialOverrides/{material_id}/{property}");
            state.watch.push(WatchEntry {
                pointer,
                watch: PreviewWatch {
                    material: material.clone(),
                    uniforms: uniforms.clone(),
                    property,
                },
            });
        }
    }

    fn resolve_material(state: &mut PreviewState, datablock_uid: &str) -> Option<Gd<Material>> {
        let entry = state
            .datablocks
            .get(datablock_uid)
            .cloned()
            .unwrap_or_default();
        let material_id = entry
            .read_sections("primitives")
            .first()
            .map(|primitive| primitive.read_text("material"))
            .unwrap_or_default();
        if let Some(cached) = state.materials.get(&material_id) {
            return cached.material.clone();
        }
        let definition = state
            .material_defs
            .get(&material_id)
            .cloned()
            .unwrap_or_default();
        let images = state.built.read_list("images");
        let built = SkMatShader::build(definition.upcast_any_dictionary(), images.upcast_any_array());
        let material = built
            .get("material")
            .and_then(|material| material.try_to::<Gd<Material>>().ok());
        state.materials.insert(
            material_id.clone(),
            PreviewMaterial {
                material: material.clone(),
            },
        );
        if !material_id.is_empty() {
            Self::register_watches(state, &material_id, &built);
        }
        material
    }

    fn build_light(entry: &VarDictionary) -> Gd<Light3D> {
        let intensity = entry.read_number("intensity", 1000.0);
        let range = entry.read_number("range", 10.0).clamp(0.1, 4096.0) as f32;
        let mut light = match entry.read_text("lightType").as_str() {
            "directional" => DirectionalLight3D::new_alloc().upcast::<Light3D>(),
            "spot" => {
                let mut spot = SpotLight3D::new_alloc().upcast::<Light3D>();
                let angle = rad_to_deg(entry.read_number("outerConeAngle", 0.78));
                spot.set_param(Param::SPOT_ANGLE, angle as f32);
                spot.set_param(Param::RANGE, range);
                spot
            }
            _ => {
                let mut omni = OmniLight3D::new_alloc().upcast::<Light3D>();
                omni.set_param(Param::RANGE, range);
                omni
            }
        };
        let color = entry
            .get("color")
            .map(|color| read_number_list(&color))
            .unwrap_or_else(|| vec![1.0, 1.0, 1.0]);
        let channel = |at: usize| color.get(at).copied().unwrap_or(1.0) as f32;
        light.set_color(Color::from_rgb(channel(0), channel(1), channel(2)));
        let energy = compute_light_energy(&light, intensity);
        light.set_param(Param::ENERGY, energy as f32);
        light.set_shadow(entry.read_flag("castShadows", false));
        light
    }

    fn add_internal_child(root: &mut Gd<Node3D>, child: &Gd<impl godot::obj::Inherits<Node>>) {
        root.add_child_ex(child)
            .force_readable_name(false)
            .internal(InternalMode::FRONT)
            .done();
    }

    fn build_node_visuals(
        state: &mut PreviewState,
        root: &mut Gd<Node3D>,
        nodes: &[VarDictionary],
        hidden: &HashSet<usize>,
    ) {
        let lights = state.manifest.read_sections("lights");
        for (index, node) in nodes.iter().enumerate() {
            match node.read_text("kind").as_str() {
                "mesh" => {
                    if hidden.contains(&index) || !node.has_key("datablock") {
                        continue;
                    }
                    let datablock = node.read_text("datablock");
                    let Some(mesh) = Self::resolve_mesh(state, &datablock) else {
                        continue;
                    };
                    let mut instance = MeshInstance3D::new_alloc();
                    instance.set_mesh(&mesh);
                    let material = Self::resolve_material(state, &datablock);
                    instance.set_material_override(material.as_ref());
                    Self::add_internal_child(root, &instance);
                    state.mesh_nodes.push(MeshNode {
                        index,
                        mesh: instance,
                    });
                }
                "light" => {
                    let light_id = node.read_text("light");
                    for entry in lights.iter().filter(|entry| entry.read_text("id") == light_id) {
                        let light = Self::build_light(entry);
                        Self::add_internal_child(root, &light);
                        state.lights.push(LightNode {
                            index,
                            light: light.clone(),
                        });
                        state.lights_by_id.insert(entry.read_text("id"), light);
                    }
                }
                _ => {}
            }
        }
    }

    fn build_cloner_modules(
        state: &mut PreviewState,
        root: &mut Gd<Node3D>,
        nodes: &[VarDictionary],
    ) {
        let Some(mut core) = state.core.clone() else {
            return;
        };
        let generators = core.bind_mut().generators();
        for generator in generators.iter_shared() {
            let Ok(generator) = generator.try_to::<VarDictionary>() else {
                continue;
            };
            let node_uid = generator.read_text("node");
            let Some(cloner_index) = nodes.iter().rposition(|node| node.read_text("uid") == node_uid)
            else {
                continue;
            };
            for module in generator.read_sections("modules") {
                let datablock = module.read_text("datablock");
                let Some(mesh) = Self::resolve_mesh(state, &datablock) else {
                    continue;
                };
                let mut multimesh = MultiMesh::new_gd();
                multimesh.set_transform_format(TransformFormat::TRANSFORM_3D);
                multimesh.set_mesh(&mesh);
                let mut holder = MultiMeshInstance3D::new_alloc();
                holder.set_multimesh(&multimesh);
                let material = Self::resolve_material(state, &datablock);
                holder.set_material_override(material.as_ref());
                Self::add_internal_child(root, &holder);
                state.modules.push(PreviewModule {
                    holder,
                    multimesh,
                    index: cloner_index,
                    generator: generator.read_text("id"),
                    symbol: module.read_text("symbol"),
                });
            }
        }
    }

    fn count_instances(core: &mut Gd<SkCore>) -> i64 {
        let generators = core.bind_mut().generators();
        generators
            .iter_shared()
            .filter_map(|generator| generator.try_to::<VarDictionary>().ok())
            .flat_map(|generator| generator.read_sections("modules"))
            .map(|module| module.read_number("count", 0.0) as i64)
            .sum()
    }

    fn resolve_active_camera(state: &mut PreviewState, nodes: &[VarDictionary]) {
        let active_id = state.manifest.read_text("activeCamera");
        let mut fallback: Option<usize> = None;
        let mut selected: Option<usize> = None;
        for (index, node) in nodes.iter().enumerate() {
            if node.read_text("kind") != "camera" {
                continue;
            }
            fallback = fallback.or(Some(index));
            if !active_id.is_empty() && node.read_text("camera") == active_id {
                selected = Some(index);
                break;
            }
        }
        state.camera_index = selected.or(fallback);
        state.camera_id = state
            .camera_index
            .and_then(|index| nodes.get(index))
            .map_or(active_id, |node| node.read_text("camera"));
    }

    fn disable_scene_cameras(start: Option<Gd<Node>>, root: &Gd<Node3D>) {
        let Some(start) = start else {
            return;
        };
        let mut stack = vec![start];
        while let Some(current) = stack.pop() {
            if current.instance_id() == root.instance_id() {
                continue;
            }
            if let Ok(mut camera) = current.clone().try_cast::<Camera3D>() {
                camera.set_current(false);
            }
            stack.extend(current.get_children().iter_shared());
        }
    }

    fn build_runtime_camera(state: &mut PreviewState, root: &mut Gd<Node3D>) {
        let mut camera = Camera3D::new_alloc();
        camera.set_name("_SKPreviewCamera");
        camera.set_keep_aspect_mode(KeepAspect::HEIGHT);
        let cameras = state.manifest.read_sections("cameras");
        let camera_id = &state.camera_id;
        let found = cameras.iter().find(|entry| entry.read_text("id") == *camera_id);
        if let Some(entry) = found {
            let fov = rad_to_deg(entry.read_number("yfov", 0.785)).clamp(5.0, 170.0);
            let near = entry.read_number("znear", 0.05).max(0.001);
            let far = entry.read_number("zfar", 1000.0).max(near + 1.0);
            camera.set_fov(fov as f32);
            camera.set_near(near as f32);
            camera.set_far(far as f32);
        }
        Self::add_internal_child(root, &camera);
        camera.set_current(true);
        camera.call_deferred("make_current", &[]);
        state.camera = Some(camera);
    }

    fn build_runtime_environment(state: &mut PreviewState, root: &mut Gd<Node3D>) {
        let mut env = Environment::new_gd();
        env.set_background(BgMode::COLOR);
        let background = resolve_background(&state.manifest);
        env.set_bg_color(background.color);
        env.set_ambient_source(AmbientSource::COLOR);
        env.set_ambient_light_color(Color::from_rgb(0.28, 0.30, 0.36));
        env.set_ambient_light_energy(if background.has_ibl { 0.35 } else { 0.05 });
        let render_settings = state.manifest.read_section("renderSettings");
        let tone = render_settings.read_section("toneMapping");
        let operator = tone
            .get("operator")
            .map_or_else(|| "ACES".to_owned(), |value| value.stringify().to_string());
        env.set_tonemapper(select_tone_mapper(&operator));
        let exposure = 2.0_f64.powf(tone.read_number("exposure", 0.0));
        env.set_tonemap_exposure(exposure.clamp(0.25, 4.0) as f32);
        let saturation = tone.read_number("saturation", 1.0);
        env.set_adjustment_enabled(!is_equal_approx(saturation, 1.0));
        env.set_adjustment_saturation(saturation.clamp(0.0, 2.0) as f32);
        let bloom = render_settings.read_section("bloom");
        if bloom.read_flag("enabled", false) {
            env.set_glow_enabled(true);
            env.set_glow_blend_mode(GlowBlendMode::ADDITIVE);
            env.set_glow_intensity(0.65);
            env.set_glow_bloom(bloom.read_number("strength", 0.2).clamp(0.05, 0.5) as f32);
            env.set_glow_hdr_bleed_threshold(0.85);
        }
        let mut world_env = WorldEnvironment::new_alloc();
        world_env.set_name("_SKPreviewWorldEnv");
        world_env.set_environment(&env);
        Self::add_internal_child(root, &world_env);
        state.environment = Some(env);
    }

    fn build_visuals(state: &mut PreviewState, root: &mut Gd<Node3D>) {
        let nodes = state.manifest.read_sections("nodes");
        let hidden = collect_hidden_indices(&state.manifest, &nodes);
        Self::build_node_visuals(state, root, &nodes, &hidden);
        Self::build_cloner_modules(state, root, &nodes);
        state.has_visuals = true;
    }

    fn build_view(state: &mut PreviewState, root: &mut Gd<Node3D>) {
        let nodes = state.manifest.read_sections("nodes");
        Self::resolve_active_camera(state, &nodes);
        if !GodotEngine::singleton().is_editor_hint() {
            Self::disable_scene_cameras(root.get_parent(), root);
            Self::build_runtime_camera(state, root);
            Self::build_runtime_environment(state, root);
        }
    }

    fn build_root(owner: &mut Gd<Node3D>, is_drawn: bool) -> Gd<Node3D> {
        let mut root = Node3D::new_alloc();
        root.set_name("_SKPreview");
        root.set_visible(is_drawn);
        Self::add_internal_child(owner, &root);
        root
    }

    fn read_scene_entries(state: &mut PreviewState) {
        state.datablocks.clear();
        for entry in state.manifest.read_sections("datablocks") {
            state.datablocks.insert(entry.read_text("uid"), entry);
        }
        state.material_defs.clear();
        for entry in state.manifest.read_sections("materialOverrides") {
            state.material_defs.insert(entry.read_text("id"), entry);
        }
    }

    fn start_simulation(state: &mut PreviewState, core: &mut Gd<SkCore>, values: &VarDictionary) {
        for (id, value) in values.iter_shared() {
            core.bind_mut().set_binding(id.stringify(), value);
        }
        core.bind_mut().tick(0.0);
        Self::apply_state(state);
    }

    fn clear_state(state: &mut PreviewState) {
        state.is_ready = false;
        state.has_visuals = false;
        state.free_camera = false;
        let root = state.root.take().filter(Gd::is_instance_valid);
        if let Some(root) = root {
            if let Some(mut parent) = root.get_parent() {
                parent.remove_child(&root);
            }
            root.free();
        }
        state.camera = None;
        state.camera_id.clear();
        state.camera_index = None;
        state.environment = None;
        state.mesh_nodes.clear();
        state.lights.clear();
        state.lights_by_id.clear();
        state.modules.clear();
        state.meshes.clear();
        state.materials.clear();
        state.watch.clear();
    }

    fn apply_light_properties(state: &PreviewState, properties: &VarDictionary) {
        for (light_id, light) in &state.lights_by_id {
            let mut light = light.clone();
            let intensity_key = format!("/lights/{light_id}/intensity");
            if let Some(intensity) = properties.read_value(&intensity_key) {
                let intensity = intensity.try_to_relaxed::<f64>().unwrap_or(0.0);
                let energy = compute_light_energy(&light, intensity);
                light.set_param(Param::ENERGY, energy as f32);
            }
            let color_key = format!("/lights/{light_id}/color");
            if let Some(color) = properties.read_value(&color_key) {
                let rgb = read_number_list(&color);
                if rgb.len() >= 3 {
                    light.set_color(Color::from_rgb(rgb[0] as f32, rgb[1] as f32, rgb[2] as f32));
                }
            }
        }
    }

    fn apply_camera_angle(state: &PreviewState, properties: &VarDictionary) {
        let Some(mut camera) = state.camera.clone().filter(|_| !state.camera_id.is_empty()) else {
            return;
        };
        let fov_key = format!("/cameras/{}/yfov", state.camera_id);
        if let Some(yfov) = properties.read_value(&fov_key) {
            let yfov = yfov.try_to_relaxed::<f64>().unwrap_or(0.785);
            camera.set_fov(rad_to_deg(yfov).clamp(5.0, 170.0) as f32);
        }
    }

    fn apply_visual_properties(state: &PreviewState, properties: &VarDictionary) {
        for entry in &state.watch {
            if let Some(value) = properties.read_value(&entry.pointer) {
                SkMatShader::apply_property(
                    entry.watch.material.clone(),
                    entry.watch.uniforms.clone().upcast_any_dictionary(),
                    GString::from(entry.watch.property.as_str()),
                    value,
                );
            }
        }
        Self::apply_light_properties(state, properties);
        let Some(mut environment) = state.environment.clone() else {
            return;
        };
        let saturation = properties.read_value("/render_settings/tone_mapping/saturation");
        let Some(saturation) = saturation else {
            return;
        };
        let saturation = saturation.try_to_relaxed::<f64>().unwrap_or(1.0);
        environment.set_adjustment_enabled(!is_equal_approx(saturation, 1.0));
        environment.set_adjustment_saturation(saturation.clamp(0.0, 2.0) as f32);
    }

    fn apply_visuals(state: &mut PreviewState, core: &mut Gd<SkCore>, worlds: &[f32]) {
        let visible = core.bind_mut().node_visible();
        let visible = visible.as_slice();
        let is_visible = |index: usize| visible.get(index) == Some(&1);
        for node in &mut state.mesh_nodes {
            node.mesh.set_transform(compute_transform(worlds, node.index));
            node.mesh.set_visible(is_visible(node.index));
        }
        for node in &mut state.lights {
            node.light.set_transform(compute_transform(worlds, node.index));
            node.light.set_visible(is_visible(node.index));
        }
        let mut total = 0;
        for module in &mut state.modules {
            let buffer = core.bind_mut().module_buffer(
                GString::from(module.generator.as_str()),
                GString::from(module.symbol.as_str()),
            );
            let count = (buffer.len() / 12) as i32;
            if count != module.multimesh.get_instance_count() {
                module.multimesh.set_instance_count(count);
            }
            module.multimesh.set_buffer(&buffer);
            module
                .holder
                .set_transform(compute_transform(worlds, module.index));
            module.holder.set_visible(is_visible(module.index));
            total += i64::from(count);
        }
        state.instances = total;
    }

    fn apply_state(state: &mut PreviewState) {
        let Some(mut core) = state.core.clone() else {
            return;
        };
        let started = Instant::now();
        let worlds = core.bind_mut().node_worlds();
        let worlds = worlds.as_slice();
        let properties = core.bind().properties();
        if state.is_drawn {
            Self::apply_visuals(state, &mut core, worlds);
            Self::apply_visual_properties(state, &properties);
        }
        Self::apply_camera_angle(state, &properties);
        let is_free_camera = state.free_camera;
        let camera_index = state
            .camera_index
            .filter(|index| has_matrix(worlds, *index));
        let camera = state.camera.as_mut().filter(|_| !is_free_camera);
        if let Some(index) = camera_index && let Some(camera) = camera {
            camera.set_transform(compute_transform(worlds, index));
        }
        state.apply_duration = started.elapsed();
    }

    fn step_state(state: &mut PreviewState, dt: Duration) {
        let Some(mut core) = state.core.clone() else {
            return;
        };
        let started = Instant::now();
        core.bind_mut().tick(dt.as_secs_f64());
        state.tick_duration = started.elapsed();
        let events = core.bind_mut().take_events();
        if !events.is_empty() {
            state.last_events = events;
        }
        Self::apply_state(state);
    }

    const SCRUB_BINDING: &'static str = "__scrub";
}

#[godot_api]
impl SkPreview {
    #[func]
    fn core_available() -> bool {
        true
    }

    #[func]
    pub(crate) fn clear(&self) {
        Self::clear_state(&mut self.state.borrow_mut());
    }

    #[func]
    fn load_built(
        &self,
        owner: Option<Gd<Node3D>>,
        built: VarDictionary,
        scrub_clip: GString,
        values: VarDictionary,
    ) -> bool {
        self.clear();
        let Some(mut owner) = owner else {
            godot_warn!("SKPreview.load_built: owner is null");
            return false;
        };
        let mut state = self.state.borrow_mut();
        let mut core = state.core.clone().unwrap_or_else(SkCore::new_gd);
        state.core = Some(core.clone());
        let manifest = built.read_section("manifest");
        let json = Json::stringify(&manifest.to_variant());
        if !core.bind_mut().load_json(json) {
            return false;
        }
        state.built = built.clone();
        state.manifest = manifest;
        let clip = scrub_clip.to_string();
        state.is_scrubbing = !clip.is_empty();
        if state.is_scrubbing {
            let clip_id = built.read_section("clip_ids").read_text(&clip);
            let clip_seconds = built.read_section("clip_durations").read_number(&clip_id, 0.0);
            state.clip_duration = Duration::try_from_secs_f64(clip_seconds).unwrap_or_default();
        }
        let mut root = Self::build_root(&mut owner, state.is_drawn);
        state.root = Some(root.clone());
        Self::read_scene_entries(&mut state);
        state.instances = Self::count_instances(&mut core);
        if state.is_drawn {
            Self::build_visuals(&mut state, &mut root);
        }
        Self::build_view(&mut state, &mut root);
        Self::start_simulation(&mut state, &mut core, &values);
        state.is_ready = true;
        true
    }

    #[func]
    fn restart(&self, values: VarDictionary) {
        let mut state = self.state.borrow_mut();
        if let (Some(mut core), true) = (state.core.clone(), state.is_ready) {
            core.bind_mut().reset();
            Self::start_simulation(&mut state, &mut core, &values);
        }
    }

    #[func]
    fn set_binding(&self, id: GString, value: Variant) {
        let state = self.state.borrow();
        if let (Some(mut core), true) = (state.core.clone(), state.is_ready) {
            core.bind_mut().set_binding(id, value);
        }
    }

    #[func]
    fn fire(&self, id: GString) {
        let state = self.state.borrow();
        if let (Some(mut core), true) = (state.core.clone(), state.is_ready) {
            core.bind_mut().fire(id);
        }
    }

    #[func]
    fn step(&self, dt: f64) {
        let mut state = self.state.borrow_mut();
        if !state.is_ready {
            return;
        }
        let step = Duration::try_from_secs_f64(dt.max(0.0)).unwrap_or_default();
        Self::step_state(&mut state, step);
    }

    #[func]
    fn resolve_scrub_bindings(&self, seconds: f64) -> VarDictionary {
        let state = self.state.borrow();
        if !state.is_ready || !state.is_scrubbing {
            return VarDictionary::new();
        }
        let fraction = if state.clip_duration.is_zero() {
            0.0
        } else {
            seconds.div(state.clip_duration.as_secs_f64()).clamp(0.0, 1.0)
        };
        vdict! { Self::SCRUB_BINDING => fraction }
    }

    #[func]
    fn scrub(&self, seconds: f64) {
        let bindings = self.resolve_scrub_bindings(seconds);
        let mut state = self.state.borrow_mut();
        let Some(mut core) = state.core.clone() else {
            return;
        };
        if bindings.is_empty() {
            return;
        }
        for (id, value) in bindings.iter_shared() {
            core.bind_mut().set_binding(id.stringify(), value);
        }
        Self::step_state(&mut state, Duration::ZERO);
    }

    #[func]
    fn set_drawn(&self, is_drawn: bool) {
        let mut state = self.state.borrow_mut();
        if state.is_drawn == is_drawn {
            return;
        }
        state.is_drawn = is_drawn;
        let Some(mut root) = state.root.clone().filter(Gd::is_instance_valid) else {
            return;
        };
        if is_drawn && state.is_ready {
            if !state.has_visuals {
                Self::build_visuals(&mut state, &mut root);
            }
            Self::apply_state(&mut state);
        }
        root.set_visible(is_drawn);
    }

    #[func]
    pub fn active_camera(&self) -> Option<Gd<Camera3D>> {
        self.state.borrow().camera.clone()
    }

    #[func]
    fn has_scene_camera(&self) -> bool {
        let state = self.state.borrow();
        state.is_ready && state.camera_index.is_some()
    }

    #[func]
    pub fn scene_camera_transform(&self) -> Transform3D {
        let state = self.state.borrow();
        if !state.is_ready {
            return Transform3D::IDENTITY;
        }
        let Some(index) = state.camera_index else {
            return Transform3D::IDENTITY;
        };
        let Some(mut core) = state.core.clone() else {
            return Transform3D::IDENTITY;
        };
        let worlds = core.bind_mut().node_worlds();
        if !has_matrix(worlds.as_slice(), index) {
            return Transform3D::IDENTITY;
        }
        compute_transform(worlds.as_slice(), index)
    }

    #[func]
    pub fn sim_time(&self) -> f64 {
        let state = self.state.borrow();
        match (&state.core, state.is_ready) {
            (Some(core), true) => core.bind().time(),
            _ => 0.0,
        }
    }

    #[func]
    pub fn layer_states(&self) -> VarDictionary {
        let state = self.state.borrow();
        match (state.core.clone(), state.is_ready) {
            (Some(mut core), true) => core.bind_mut().layer_states(),
            _ => VarDictionary::new(),
        }
    }

    #[func]
    pub fn apply(&self) {
        let mut state = self.state.borrow_mut();
        if state.core.is_some() {
            Self::apply_state(&mut state);
        }
    }

    #[func]
    pub fn read_is_ready(&self) -> bool {
        self.state.borrow().is_ready
    }

    #[func]
    pub fn read_free_camera(&self) -> bool {
        self.state.borrow().free_camera
    }

    #[func]
    pub fn replace_free_camera(&self, free_camera: bool) {
        self.state.borrow_mut().free_camera = free_camera;
    }

    #[func]
    fn read_last_events(&self) -> PackedStringArray {
        self.state.borrow().last_events.clone()
    }

    #[func]
    pub fn read_stats(&self) -> VarDictionary {
        let state = self.state.borrow();
        vdict! {
            "tick_ms" => state.tick_duration.as_micros() as f64 / 1000.0,
            "apply_ms" => state.apply_duration.as_micros() as f64 / 1000.0,
            "instances" => state.instances,
            "modules" => state.modules.len() as i64,
        }
    }
}

#[godot_api]
impl IRefCounted for SkPreview {
    fn init(_base: Base<RefCounted>) -> Self {
        Self {
            is_ready: PhantomVar::default(),
            free_camera: PhantomVar::default(),
            last_events: PhantomVar::default(),
            stats: PhantomVar::default(),
            state: RefCell::new(PreviewState::new()),
        }
    }
}
