@tool
class_name SKPreview
extends RefCounted

const SCRUB_BINDING := "__scrub"
const POINT_LIGHT_DIVISOR := 250000.0
const DIRECTIONAL_LIGHT_DIVISOR := 120000.0

var core: Object
var is_ready := false
var free_camera := false
var last_events := PackedStringArray()
var stats := {"tick_ms": 0.0, "apply_ms": 0.0, "instances": 0, "modules": 0}

var _root: Node3D
var _manifest: Dictionary
var _built: Dictionary
var _camera: Camera3D
var _camera_id := ""
var _camera_index := -1
var _environment: Environment
var _mesh_nodes := {}
var _lights := {}
var _lights_by_id := {}
var _modules := {}
var _meshes := {}
var _materials := {}
var _watch := {}
var _datablocks := {}
var _material_defs := {}
var _clip_duration := 0.0
var _scrubbing := false


static func core_available() -> bool:
	return ClassDB.class_exists("SKCore")


func load_built(owner: Node3D, built: Dictionary, scrub_clip: String, values: Dictionary) -> bool:
	clear()
	if not core_available():
		push_warning("SceneKit: the SKCore extension is not loaded, preview disabled")
		return false
	if core == null:
		core = ClassDB.instantiate("SKCore")
	if core == null:
		return false
	_built = built
	_manifest = built.manifest
	if not core.load_json(JSON.stringify(_manifest)):
		return false
	_scrubbing = scrub_clip != ""
	if _scrubbing:
		_clip_duration = float(built.clip_durations.get(built.clip_ids.get(scrub_clip, ""), 0.0))
	_root = Node3D.new()
	_root.name = "_SKPreview"
	owner.add_child(_root, false, Node.INTERNAL_MODE_FRONT)
	_datablocks.clear()
	for entry in _manifest.datablocks:
		_datablocks[entry.uid] = entry
	_material_defs.clear()
	for entry in _manifest.materialOverrides:
		_material_defs[entry.id] = entry
	_build_visuals()
	for id in values:
		core.set_binding(id, values[id])
	core.tick(0.0)
	apply()
	is_ready = true
	return true


func clear() -> void:
	is_ready = false
	free_camera = false
	if _root != null and is_instance_valid(_root):
		if _root.get_parent() != null:
			_root.get_parent().remove_child(_root)
		_root.free()
	_root = null
	_camera = null
	_camera_id = ""
	_camera_index = -1
	_environment = null
	_mesh_nodes.clear()
	_lights.clear()
	_lights_by_id.clear()
	_modules.clear()
	_meshes.clear()
	_materials.clear()
	_watch.clear()


func set_binding(id: String, value: Variant) -> void:
	if core != null and is_ready:
		core.set_binding(id, value)


func fire(id: String) -> void:
	if core != null and is_ready:
		core.fire(id)


func step(dt: float) -> void:
	if not is_ready:
		return
	var started := Time.get_ticks_usec()
	core.tick(dt)
	stats.tick_ms = (Time.get_ticks_usec() - started) / 1000.0
	var events: PackedStringArray = core.take_events()
	if not events.is_empty():
		last_events = events
	apply()


func scrub(seconds: float) -> void:
	if not is_ready or not _scrubbing:
		return
	var fraction := clampf(seconds / _clip_duration, 0.0, 1.0) if _clip_duration > 0.0 else 0.0
	core.set_binding(SCRUB_BINDING, fraction)
	step(0.0)


func active_camera() -> Camera3D:
	return _camera


func has_scene_camera() -> bool:
	return is_ready and _camera_index >= 0


func scene_camera_transform() -> Transform3D:
	if not is_ready or _camera_index < 0:
		return Transform3D.IDENTITY
	var worlds: PackedFloat32Array = core.node_worlds()
	if (_camera_index + 1) * 16 > worlds.size():
		return Transform3D.IDENTITY
	return transform_at(worlds, _camera_index)


func sim_time() -> float:
	if core == null or not is_ready:
		return 0.0
	return float(core.time())


func layer_states() -> Dictionary:
	if core == null or not is_ready:
		return {}
	return core.layer_states()


func _build_visuals() -> void:
	var nodes: Array = _manifest.nodes
	var hidden := {}
	for generator in _manifest.generators:
		if not generator.has("cloner"):
			continue
		for uid in generator.cloner.get("sources", []):
			for index in nodes.size():
				if nodes[index].uid == uid:
					_hide_subtree(nodes, index, hidden)
	var index_of_uid := {}
	for index in nodes.size():
		index_of_uid[nodes[index].uid] = index
	for index in nodes.size():
		var node: Dictionary = nodes[index]
		match node.kind:
			"mesh":
				if hidden.has(index) or not node.has("datablock"):
					continue
				var mesh := _mesh_for(String(node.datablock))
				if mesh == null:
					continue
				var instance := MeshInstance3D.new()
				instance.mesh = mesh
				instance.material_override = _material_for(String(node.datablock))
				_root.add_child(instance, false, Node.INTERNAL_MODE_FRONT)
				_mesh_nodes[index] = instance
			"light":
				for light in _manifest.lights:
					if light.id == node.get("light", ""):
						var made := _make_light(light)
						_root.add_child(made, false, Node.INTERNAL_MODE_FRONT)
						_lights[index] = made
						_lights_by_id[String(light.id)] = made
	var total := 0
	for generator in core.generators():
		var cloner_index: int = index_of_uid.get(generator.node, -1)
		if cloner_index < 0:
			continue
		for module in generator.modules:
			var mesh := _mesh_for(String(module.datablock))
			if mesh == null:
				continue
			var multimesh := MultiMesh.new()
			multimesh.transform_format = MultiMesh.TRANSFORM_3D
			multimesh.mesh = mesh
			var holder := MultiMeshInstance3D.new()
			holder.multimesh = multimesh
			holder.material_override = _material_for(String(module.datablock))
			_root.add_child(holder, false, Node.INTERNAL_MODE_FRONT)
			_modules["%s|%s" % [generator.id, module.symbol]] = {"holder": holder, "multimesh": multimesh, "index": cloner_index, "generator": String(generator.id), "symbol": String(module.symbol)}
			total += int(module.count)
	stats.instances = total
	stats.modules = _modules.size()
	_resolve_active_camera(nodes)
	if not Engine.is_editor_hint():
		_disable_scene_cameras(_root.get_parent())
		_build_runtime_camera()
		_build_runtime_environment()


func _disable_scene_cameras(node: Node) -> void:
	if node == null:
		return
	var stack: Array[Node] = [node]
	while not stack.is_empty():
		var current: Node = stack.pop_back()
		if current == _root:
			continue
		if current is Camera3D:
			(current as Camera3D).current = false
		for child in current.get_children():
			stack.append(child)


func _resolve_active_camera(nodes: Array) -> void:
	var active_id := String(_manifest.get("activeCamera", ""))
	var fallback_index := -1
	_camera_index = -1
	for index in nodes.size():
		var node: Dictionary = nodes[index]
		if String(node.get("kind", "")) != "camera":
			continue
		if fallback_index < 0:
			fallback_index = index
		if active_id != "" and String(node.get("camera", "")) == active_id:
			_camera_index = index
			break
	if _camera_index < 0:
		_camera_index = fallback_index
	_camera_id = String(nodes[_camera_index].get("camera", "")) if _camera_index >= 0 else active_id


func _build_runtime_camera() -> void:
	var camera := Camera3D.new()
	camera.name = "_SKPreviewCamera"
	camera.keep_aspect = Camera3D.KEEP_HEIGHT
	for entry in _manifest.get("cameras", []):
		if String(entry.get("id", "")) == _camera_id:
			camera.fov = clampf(rad_to_deg(float(entry.get("yfov", 0.785))), 5.0, 170.0)
			camera.near = maxf(float(entry.get("znear", 0.05)), 0.001)
			camera.far = maxf(float(entry.get("zfar", 1000.0)), camera.near + 1.0)
			break
	_root.add_child(camera, false, Node.INTERNAL_MODE_FRONT)
	camera.current = true
	camera.call_deferred("make_current")
	_camera = camera


func _build_runtime_environment() -> void:
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	var bg_color := Color.BLACK
	var has_ibl := false
	var scene_block: Dictionary = _manifest.get("scene", {})
	for item in scene_block.get("environments", []):
		var source: Dictionary = item.get("source", {})
		var source_type := String(source.get("type", ""))
		if source_type == "color":
			var rgb: Array = source.get("color", [0.0, 0.0, 0.0])
			if rgb.size() >= 3:
				bg_color = Color(float(rgb[0]), float(rgb[1]), float(rgb[2]))
		elif source_type == "custom":
			has_ibl = true
	env.background_color = bg_color
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.28, 0.30, 0.36)
	env.ambient_light_energy = 0.35 if has_ibl else 0.05
	var render_settings: Dictionary = _manifest.get("renderSettings", {})
	var tone: Dictionary = render_settings.get("toneMapping", {})
	match String(tone.get("operator", "ACES")):
		"FILMIC":
			env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
		"LINEAR":
			env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
		"AGX":
			env.tonemap_mode = Environment.TONE_MAPPER_AGX
		_:
			env.tonemap_mode = Environment.TONE_MAPPER_ACES
	var exposure_ev := float(tone.get("exposure", 0.0))
	env.tonemap_exposure = clampf(pow(2.0, exposure_ev), 0.25, 4.0)
	var saturation := float(tone.get("saturation", 1.0))
	env.adjustment_enabled = not is_equal_approx(saturation, 1.0)
	env.adjustment_saturation = clampf(saturation, 0.0, 2.0)
	var bloom: Dictionary = render_settings.get("bloom", {})
	if bool(bloom.get("enabled", false)):
		env.glow_enabled = true
		env.glow_blend_mode = Environment.GLOW_BLEND_MODE_ADDITIVE
		env.glow_intensity = 0.65
		env.glow_bloom = clampf(float(bloom.get("strength", 0.2)), 0.05, 0.5)
		env.glow_hdr_threshold = 0.85
	var world_env := WorldEnvironment.new()
	world_env.name = "_SKPreviewWorldEnv"
	world_env.environment = env
	_root.add_child(world_env, false, Node.INTERNAL_MODE_FRONT)
	_environment = env


func _hide_subtree(nodes: Array, index: int, hidden: Dictionary) -> void:
	if hidden.has(index):
		return
	hidden[index] = true
	for child in nodes[index].children:
		_hide_subtree(nodes, int(child), hidden)


func _mesh_for(uid: String) -> Mesh:
	if _meshes.has(uid):
		return _meshes[uid]
	var mesh: Mesh = null
	var entry: Dictionary = _datablocks.get(uid, {})
	if entry.has("procedural"):
		var procedural: Dictionary = entry.procedural
		var arrays: Dictionary = {}
		if procedural.type == "sphere":
			var segments := int(procedural.get("segments", 16))
			arrays = core.sphere_mesh(float(procedural.get("radius", 0.5)), segments, maxi(segments / 2, 2))
		elif procedural.type == "plane":
			var size: Array = procedural.get("size", [1, 1])
			var seg: Array = procedural.get("segments", [1, 1])
			arrays = core.plane_mesh(float(size[0]), float(size[1]), int(seg[0]), int(seg[1]), String(procedural.get("orientation", "posY")))
		if not arrays.is_empty():
			var data := []
			data.resize(Mesh.ARRAY_MAX)
			data[Mesh.ARRAY_VERTEX] = arrays.positions
			data[Mesh.ARRAY_NORMAL] = arrays.normals
			data[Mesh.ARRAY_TEX_UV] = arrays.uvs
			data[Mesh.ARRAY_INDEX] = arrays.indices
			var array_mesh := ArrayMesh.new()
			array_mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, data)
			mesh = array_mesh
	elif _built.meshes.has(uid):
		mesh = _built.meshes[uid]
	_meshes[uid] = mesh
	return mesh


func _material_for(datablock_uid: String) -> Material:
	var entry: Dictionary = _datablocks.get(datablock_uid, {})
	var material_id := ""
	if not entry.get("primitives", []).is_empty():
		material_id = String(entry.primitives[0].get("material", ""))
	if _materials.has(material_id):
		return _materials[material_id].material
	var built := SKMatShader.build(_material_defs.get(material_id, {}), _built.images)
	_materials[material_id] = built
	if material_id != "":
		for property in built.uniforms:
			_watch["/materialOverrides/%s/%s" % [material_id, property]] = {"material": built.material, "uniforms": built.uniforms, "property": property}
	return built.material


func _make_light(entry: Dictionary) -> Light3D:
	var light: Light3D
	var intensity := float(entry.get("intensity", 1000.0))
	match String(entry.get("lightType", "point")):
		"directional":
			light = DirectionalLight3D.new()
		"spot":
			var spot := SpotLight3D.new()
			spot.spot_angle = rad_to_deg(float(entry.get("outerConeAngle", 0.78)))
			spot.spot_range = clampf(float(entry.get("range", 10.0)), 0.1, 4096.0)
			light = spot
		_:
			var omni := OmniLight3D.new()
			omni.omni_range = clampf(float(entry.get("range", 10.0)), 0.1, 4096.0)
			light = omni
	var color: Array = entry.get("color", [1, 1, 1])
	light.light_color = Color(float(color[0]), float(color[1]), float(color[2]))
	light.light_energy = _light_energy(light, intensity)
	light.shadow_enabled = bool(entry.get("castShadows", false))
	return light


static func _light_energy(light: Light3D, intensity: float) -> float:
	if intensity <= 0.0:
		return 0.0
	if light is DirectionalLight3D:
		return clampf(intensity / DIRECTIONAL_LIGHT_DIVISOR, 0.0, 6.0)
	return clampf(intensity / POINT_LIGHT_DIVISOR, 0.0, 6.0)


static func transform_at(worlds: PackedFloat32Array, index: int) -> Transform3D:
	var o := index * 16
	return Transform3D(
		Basis(Vector3(worlds[o], worlds[o + 1], worlds[o + 2]), Vector3(worlds[o + 4], worlds[o + 5], worlds[o + 6]), Vector3(worlds[o + 8], worlds[o + 9], worlds[o + 10])),
		Vector3(worlds[o + 12], worlds[o + 13], worlds[o + 14]),
	)


func apply() -> void:
	var started := Time.get_ticks_usec()
	var worlds: PackedFloat32Array = core.node_worlds()
	var visible: PackedByteArray = core.node_visible()
	for index in _mesh_nodes:
		var instance: MeshInstance3D = _mesh_nodes[index]
		instance.transform = transform_at(worlds, index)
		instance.visible = visible[index] == 1
	for index in _lights:
		var light: Light3D = _lights[index]
		light.transform = transform_at(worlds, index)
		light.visible = visible[index] == 1
	var total := 0
	for key in _modules:
		var module: Dictionary = _modules[key]
		var multimesh: MultiMesh = module.multimesh
		var buffer: PackedFloat32Array = core.module_buffer(module.generator, module.symbol)
		var count := buffer.size() / 12
		if count != multimesh.instance_count:
			multimesh.instance_count = count
		multimesh.buffer = buffer
		var holder: MultiMeshInstance3D = module.holder
		holder.transform = transform_at(worlds, module.index)
		holder.visible = visible[module.index] == 1
		total += count
	stats.instances = total
	_apply_properties()
	if _camera != null and _camera_index >= 0 and not free_camera:
		if (_camera_index + 1) * 16 <= worlds.size():
			_camera.transform = transform_at(worlds, _camera_index)
	stats.apply_ms = (Time.get_ticks_usec() - started) / 1000.0


func _apply_properties() -> void:
	var properties: Dictionary = core.properties()
	if properties.is_empty():
		return
	for pointer in _watch:
		if properties.has(pointer):
			var watched: Dictionary = _watch[pointer]
			SKMatShader.apply_property(watched.material, watched.uniforms, watched.property, properties[pointer])
	for light_id in _lights_by_id:
		var light: Light3D = _lights_by_id[light_id]
		var intensity_key := "/lights/%s/intensity" % light_id
		if properties.has(intensity_key):
			light.light_energy = _light_energy(light, float(properties[intensity_key]))
		var color_key := "/lights/%s/color" % light_id
		if properties.has(color_key):
			var rgb: Variant = properties[color_key]
			if (rgb is PackedFloat32Array or rgb is Array) and rgb.size() >= 3:
				light.light_color = Color(float(rgb[0]), float(rgb[1]), float(rgb[2]))
	if _camera != null and _camera_id != "":
		var fov_key := "/cameras/%s/yfov" % _camera_id
		if properties.has(fov_key):
			_camera.fov = clampf(rad_to_deg(float(properties[fov_key])), 5.0, 170.0)
	if _environment != null and properties.has("/render_settings/tone_mapping/saturation"):
		var sat := float(properties["/render_settings/tone_mapping/saturation"])
		_environment.adjustment_enabled = not is_equal_approx(sat, 1.0)
		_environment.adjustment_saturation = clampf(sat, 0.0, 2.0)
