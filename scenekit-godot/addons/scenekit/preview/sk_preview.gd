@tool
class_name SKPreview
extends RefCounted

const SCRUB_BINDING := "__scrub"
const LIGHT_ENERGY_DIVISOR := 100000.0

var core: Object
var is_ready := false
var last_events := PackedStringArray()
var stats := {"tick_ms": 0.0, "apply_ms": 0.0, "instances": 0, "modules": 0}

var _root: Node3D
var _manifest: Dictionary
var _built: Dictionary
var _mesh_nodes := {}
var _lights := {}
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
	if _root != null and is_instance_valid(_root):
		if _root.get_parent() != null:
			_root.get_parent().remove_child(_root)
		_root.free()
	_root = null
	_mesh_nodes.clear()
	_lights.clear()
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
	light.light_color = Color(color[0], color[1], color[2])
	light.light_energy = clampf(intensity / LIGHT_ENERGY_DIVISOR, 0.02, 8.0)
	light.shadow_enabled = bool(entry.get("castShadows", false))
	return light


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
	if not _watch.is_empty():
		var properties: Dictionary = core.properties()
		for pointer in _watch:
			if properties.has(pointer):
				var watched: Dictionary = _watch[pointer]
				SKMatShader.apply_property(watched.material, watched.uniforms, watched.property, properties[pointer])
	stats.apply_ms = (Time.get_ticks_usec() - started) / 1000.0
