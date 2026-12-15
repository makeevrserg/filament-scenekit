@tool
class_name SKExporter
extends RefCounted

const ROOT_ENV := "SCENEKIT_ROOT"
const ROOT_HINT := "set SCENEKIT_ROOT to the filament-scenekit checkout, or symlink res://addons/scenekit to <checkout>/scenekit-godot/addons/scenekit"
const PACKED_MANIFEST := "packed/manifest.json"
const BUNDLE_EXTENSION := ".sks"
const MANIFEST_VERSION := 8
const SCRUB_BINDING := "__scrub"
const SCRUB_LAYER := "__scrub"

var warnings := PackedStringArray()

var _root: Node3D
var _nodes: Array[Dictionary] = []
var _kind_of := {}
var _uid_of := {}
var _index_of := {}
var _id_of := {}
var _used_uids := {}
var _counters := {}
var _generators: Array[Dictionary] = []
var _effectors: Array[Dictionary] = []
var _fields: Array[Dictionary] = []
var _lights: Array[Dictionary] = []
var _cameras: Array[Dictionary] = []
var _deformers: Array[Dictionary] = []
var _datablocks: Array[Dictionary] = []
var _materials: Array[Dictionary] = []
var _material_ids := {}
var _images: Array[Texture2D] = []
var _image_index := {}
var _meshes := {}
var _files := {}
var _copies := {}
var _timelines := SKTimelines.new()


static func repo_root() -> String:
	var root := OS.get_environment(ROOT_ENV)
	if root != "":
		return root
	var addons := ProjectSettings.globalize_path("res://addons")
	var dir := DirAccess.open(addons)
	if dir == null or not dir.is_link("scenekit"):
		return ""
	var target := dir.read_link("scenekit")
	if target.is_relative_path():
		target = addons.path_join(target)
	return target.simplify_path().get_base_dir().get_base_dir().get_base_dir()


static func output_dir(scene_name: String) -> String:
	var root := repo_root()
	if root == "":
		return ""
	return root.path_join("build/scenes").path_join(SKUtil.id_safe(scene_name))


static func resolve_export_plan(scene: Node3D, out_dir := "", run_matgen := true) -> Dictionary:
	var target := (out_dir if out_dir != "" else output_dir(String(scene.name))).rstrip("/")
	if target == "":
		return {"ok": false, "dir": "", "bundle": "", "warnings": PackedStringArray(["no output dir: " + ROOT_HINT]), "matgen": {}, "pack": {}}
	var is_bundle_target := target.ends_with(BUNDLE_EXTENSION)
	if is_bundle_target and not run_matgen:
		return {"ok": false, "dir": target, "bundle": "", "warnings": PackedStringArray(["cannot write .sks bundle with --no-matgen"]), "matgen": {}, "pack": {}}
	return {
		"ok": true,
		"dir": target,
		"is_bundle_target": is_bundle_target,
		"work_dir": target + ".staging" if is_bundle_target else target,
		"bundle_path": target if is_bundle_target else target + BUNDLE_EXTENSION,
		"run_matgen": run_matgen,
	}


static func export_scene(scene: Node3D, out_dir := "", run_matgen := true) -> Dictionary:
	var plan := resolve_export_plan(scene, out_dir, run_matgen)
	if not bool(plan.ok):
		return plan
	var exporter := SKExporter.new()
	var built := exporter.build(scene)
	var work_dir := String(plan.work_dir)
	var bundle_path := String(plan.bundle_path)
	var report := exporter.write(built, work_dir, run_matgen, bundle_path)
	if bool(plan.is_bundle_target):
		_remove_dir_recursive(work_dir)
	report["dir"] = String(plan.dir)
	report["bundle"] = bundle_path if run_matgen and report.ok else ""
	report["warnings"] = exporter.warnings
	report["audit"] = built.get("audit", {})
	return report


func build(scene: Node3D, scrub_clip := "") -> Dictionary:
	_root = scene
	_check_rest_state(scene)
	_walk(scene, -1)
	_define_nodes()
	_define_extra_materials(scene)
	var manifest := _manifest(scene)
	if scrub_clip != "":
		_scrub_manifest(manifest, scrub_clip)
	var audit := {}
	if scene is SKScene:
		audit = SKPerfAudit.audit_scene(scene as SKScene)
		for entry in audit.get("findings", []):
			var severity := String(entry.get("severity", SKPerfAudit.SEVERITY_LOW))
			if severity == SKPerfAudit.SEVERITY_HIGH or severity == SKPerfAudit.SEVERITY_MED:
				_warn(SKPerfAudit.format_warning(entry))
	var image_list: Array = []
	for texture in _images:
		image_list.append(texture)
	return {
		"manifest": manifest,
		"images": image_list,
		"meshes": _meshes,
		"files": _files,
		"copies": _copies,
		"warnings": warnings,
		"audit": audit,
		"clip_ids": _timelines.clip_ids,
		"clip_durations": _timelines.durations,
	}


func write_image(built: Dictionary, dir: String, index: int) -> void:
	var manifest: Dictionary = built.manifest
	var texture: Texture2D = built.images[index]
	var path: String = dir + "/" + String(manifest.images[index].uri)
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var image := texture.get_image()
	if image == null:
		warnings.append("texture %d has no image data" % index)
		return
	if image.is_compressed():
		image.decompress()
	image.save_png(path)


func write_manifest_and_files(built: Dictionary, dir: String) -> bool:
	var ok := true
	DirAccess.make_dir_recursive_absolute(dir)
	for relative in built.files:
		var path: String = dir + "/" + String(relative)
		DirAccess.make_dir_recursive_absolute(path.get_base_dir())
		var file := FileAccess.open(path, FileAccess.WRITE)
		if file == null:
			ok = false
			continue
		file.store_buffer(built.files[relative])
	for relative in built.copies:
		var path: String = dir + "/" + String(relative)
		DirAccess.make_dir_recursive_absolute(path.get_base_dir())
		DirAccess.copy_absolute(ProjectSettings.globalize_path(built.copies[relative]), path)
	var manifest_path := dir + "/manifest.json"
	DirAccess.remove_absolute(dir + "/" + PACKED_MANIFEST)
	var out := FileAccess.open(manifest_path, FileAccess.WRITE)
	if out == null:
		return false
	out.store_string(JSON.stringify(built.manifest, "\t"))
	out.close()
	return ok


static func tool_steps(dir: String, bundle_path := "") -> Array[Dictionary]:
	var manifest_path := dir + "/manifest.json"
	var pack_args: PackedStringArray = [dir]
	if bundle_path != "":
		pack_args.append_array(PackedStringArray([
			"--bundle",
			bundle_path,
			"--profile",
			"universal",
			"--mobile-materials",
			dir + "/materials-mobile",
			"--desktop-materials",
			dir + "/materials",
		]))
	return [
		{
			"key": "matgen",
			"label": "Compiling desktop shaders",
			"tool": "sk-matgen",
			"args": PackedStringArray([
				manifest_path,
				dir + "/materials",
				"--compile",
				"desktop",
				"--matc-arg",
				"-a",
				"--matc-arg",
				"opengl",
				"--matc-arg",
				"-a",
				"--matc-arg",
				"vulkan",
			]),
		},
		{
			"key": "matgen_mobile",
			"label": "Compiling mobile shaders",
			"tool": "sk-matgen",
			"args": PackedStringArray([
				manifest_path,
				dir + "/materials-mobile",
				"--compile",
				"android",
			]),
		},
		{
			"key": "pack",
			"label": "Packing textures & bundle",
			"tool": "sk-pack",
			"args": pack_args,
		},
	]


static func resolve_tool(name: String) -> Dictionary:
	var root := repo_root()
	if root == "":
		return {"ok": false, "path": "", "error": name + " not found: " + ROOT_HINT}
	var tool := root.path_join("core/target/release").path_join(name)
	if not FileAccess.file_exists(tool):
		return {"ok": false, "path": "", "error": name + " not found at " + tool + ": cargo build --release -p sk-matgen -p sk-pack"}
	return {"ok": true, "path": tool, "error": ""}


static func cleanup_dir(path: String) -> void:
	_remove_dir_recursive(path)


func write(built: Dictionary, dir: String, run_matgen: bool, bundle_path := "") -> Dictionary:
	var report := {"ok": true, "matgen": {}, "matgen_mobile": {}, "pack": {}}
	DirAccess.make_dir_recursive_absolute(dir)
	var manifest: Dictionary = built.manifest
	for i in manifest.images.size():
		write_image(built, dir, i)
	if not write_manifest_and_files(built, dir):
		report.ok = false
		return report
	if run_matgen:
		for step in tool_steps(dir, bundle_path):
			var key := String(step.key)
			var result := _run_tool(String(step.tool), step.args)
			report[key] = result
			if int(result.get("code", 1)) != 0:
				report.ok = false
				return report
	return report


static func _remove_dir_recursive(path: String) -> void:
	var dir := DirAccess.open(path)
	if dir == null:
		return
	dir.include_hidden = true
	dir.list_dir_begin()
	var name := dir.get_next()
	while name != "":
		if name != "." and name != "..":
			var child := path.path_join(name)
			if dir.current_is_dir():
				_remove_dir_recursive(child)
			else:
				DirAccess.remove_absolute(child)
		name = dir.get_next()
	dir.list_dir_end()
	DirAccess.remove_absolute(path)


func _run_tool(name: String, arguments: PackedStringArray) -> Dictionary:
	var resolved := resolve_tool(name)
	if not bool(resolved.ok):
		return {"code": -1, "output": String(resolved.error)}
	var lines := []
	var code := OS.execute(String(resolved.path), arguments, lines, true)
	return {"code": code, "output": "\n".join(lines)}


func _warn(text: String) -> void:
	warnings.append(text)


func _count(kind: String) -> int:
	_counters[kind] = int(_counters.get(kind, 0)) + 1
	return _counters[kind]


func _walk(parent: Node, parent_index: int) -> void:
	for child in parent.get_children():
		if not child is Node3D:
			continue
		var node := child as Node3D
		var index := _nodes.size()
		var uid := _uid_for(node)
		var kind := _kind_for(node)
		var rotation := node.rotation
		var entry := {
			"uid": uid,
			"kind": kind,
			"name": String(node.name),
			"translation": SKUtil.vec3(node.position),
			"rotation": _quat(node),
			"scale": SKUtil.vec3(node.scale),
			"children": [],
			"visible": node.visible,
		}
		if not rotation.is_zero_approx():
			entry["rotationEuler"] = SKUtil.vec3(rotation)
			if SKUtil.rotation_order(node) != "xyz":
				entry["rotationOrder"] = SKUtil.rotation_order(node)
		_nodes.append(entry)
		_kind_of[node] = kind
		_uid_of[node] = uid
		_index_of[node] = index
		if parent_index >= 0:
			_nodes[parent_index]["children"].append(index)
		match kind:
			"effector":
				var effector_id := "%s_%d" % [String((node as SKEffector).type), _count("effector")]
				_id_of[node] = effector_id
				entry["effector"] = effector_id
			"field":
				var field_id := "%s_field_%d" % [String((node as SKField).shape_type), _count("field")]
				_id_of[node] = field_id
				entry["field"] = field_id
			"cloner":
				var cloner_id := "cloner_%d" % _count("generator")
				_id_of[node] = cloner_id
				entry["generator"] = cloner_id
			"lsystem":
				var system_id := "lsystem_%d" % _count("generator")
				if (node as SKLSystem).generator_id != "":
					system_id = (node as SKLSystem).generator_id
				_id_of[node] = system_id
				entry["generator"] = system_id
			"light":
				var light_id := "light_%d" % _count("light")
				_id_of[node] = light_id
				entry["light"] = light_id
			"camera":
				var camera_id := "camera_%d" % _count("camera")
				_id_of[node] = camera_id
				entry["camera"] = camera_id
			"deformer":
				var deformer_id := "bend_%d" % _count("deformer")
				_id_of[node] = deformer_id
				entry["deformer"] = deformer_id
			"mesh":
				var mesh := node as SKMesh
				if mesh.datablock != null:
					mesh.datablock.ensure_uid()
					entry["datablock"] = mesh.datablock.uid
		_walk(node, index)


func _kind_for(node: Node3D) -> String:
	if node is SKMesh:
		return "mesh"
	if node is SKCloner:
		return "cloner"
	if node is SKEffector:
		return "effector"
	if node is SKField:
		return "field"
	if node is SKLight:
		return "light"
	if node is SKLSystem:
		return "lsystem"
	if node is SKDeformer:
		return "deformer"
	if node is Camera3D:
		return "camera"
	return "group"


func _uid_for(node: Node3D) -> String:
	var uid := ""
	if node is SKBlock:
		var block := node as SKBlock
		block.ensure_uid()
		uid = block.uid
	elif node is SKCamera:
		var camera := node as SKCamera
		camera.ensure_uid()
		uid = camera.uid
	else:
		uid = SKUtil.uuid_from("node/" + String(_root.get_path_to(node)))
	if _used_uids.has(uid):
		var replacement := SKUtil.uuid_from(uid + String(_root.get_path_to(node)))
		_warn("duplicate uid %s on %s, exported as %s" % [uid, _root.get_path_to(node), replacement])
		uid = replacement
	_used_uids[uid] = true
	return uid


func _quat(node: Node3D) -> Array:
	var q := node.basis.get_rotation_quaternion().normalized()
	return [q.x, q.y, q.z, q.w]


func _resolve_uid(from: Node, path: NodePath) -> Variant:
	if String(path) == "":
		return null
	var target := from.get_node_or_null(path)
	if target == null or not _uid_of.has(target):
		_warn("%s: path %s does not resolve to an exported node" % [from.name, path])
		return null
	return _uid_of[target]


func pointer_for(target: Object) -> String:
	if target == null or not _kind_of.has(target):
		return ""
	match _kind_of[target]:
		"effector":
			return "/effectors/" + _id_of[target]
		"field":
			return "/fields/" + _id_of[target]
		"cloner", "lsystem":
			return "/generators/" + _id_of[target]
		"light":
			return "/lights/" + _id_of[target]
		"camera":
			return "/cameras/" + _id_of[target]
		"deformer":
			return "/deformers/" + _id_of[target]
	return "/node/" + _uid_of[target]


func id_of(target: Object) -> String:
	return _id_of.get(target, "")


func uid_of(target: Object) -> String:
	return _uid_of.get(target, "")


func material_id(material: SKMaterial) -> String:
	if material == null:
		return ""
	if _material_ids.has(material):
		return _material_ids[material]
	var id := material.material_id
	if id == "":
		var n := _material_ids.size() + 1
		id = "material_%d" % n
		while _material_ids.values().has(id):
			n += 1
			id = "material_%d" % n
	_material_ids[material] = id
	return id


func _define_nodes() -> void:
	var seen_datablocks := {}
	for node in _index_of:
		match _kind_of[node]:
			"mesh":
				_define_mesh(node, seen_datablocks)
			"cloner":
				_generators.append(_cloner(node))
			"lsystem":
				_generators.append(_lsystem(node))
			"effector":
				_effectors.append(_effector(node))
			"field":
				_fields.append(_field(node))
			"light":
				_lights.append(_light(node))
			"camera":
				_cameras.append(_camera(node))
			"deformer":
				_deformers.append(_deformer(node))


func _define_extra_materials(scene: Node3D) -> void:
	var sk := scene as SKScene
	if sk == null:
		return
	for material in sk.materials:
		if material == null:
			continue
		var id := material_id(material)
		if not _materials.any(func(m): return m.id == id):
			material.ensure_uid()
			var label := material.resource_name if material.resource_name != "" else id
			_materials.append(material.manifest(id, label, _register_image))


func _define_mesh(node: SKMesh, seen: Dictionary) -> void:
	var block := node.datablock
	if block == null:
		_warn("%s: mesh has no datablock" % node.name)
		return
	var mat_id := material_id(node.material)
	_register_material(node.material, node)
	for surface_material in node.surface_materials:
		_register_material(surface_material, node)
	if seen.has(block.uid):
		if seen[block.uid] != mat_id:
			_warn("%s: shares datablock %s with another mesh that uses material '%s'; the first material wins" % [node.name, block.uid, seen[block.uid]])
		return
	seen[block.uid] = mat_id
	var primitive := {"topology": "triangles", "attributes": []}
	if mat_id != "":
		primitive["material"] = mat_id
	var entry := {"uid": block.uid, "name": String(node.name), "primitives": [primitive]}
	if block is SKSphere:
		entry["procedural"] = {"type": "sphere", "radius": block.radius, "segments": block.segments, "topology": block.topology}
	elif block is SKPlane:
		entry["procedural"] = {"type": "plane", "size": SKUtil.json_value(block.size), "segments": SKUtil.json_value(block.segments), "orientation": block.orientation}
	elif block is SKImportedMesh:
		if block.mesh == null:
			_warn("%s: imported mesh has no Mesh" % node.name)
			return
		_import_mesh(block, entry, mat_id, node)
		_meshes[block.uid] = block.mesh
	_datablocks.append(entry)


func _register_material(material: SKMaterial, node: SKMesh) -> void:
	if material == null:
		return
	var id := material_id(material)
	if _materials.any(func(m): return m.id == id):
		return
	material.ensure_uid()
	var label := material.resource_name if material.resource_name != "" else String(node.name)
	_materials.append(material.manifest(id, label, _register_image))


func _import_mesh(block: SKImportedMesh, entry: Dictionary, mat_id: String, node: SKMesh) -> void:
	var uri := "assets/datablocks/%s.bin" % block.uid
	var bytes := PackedByteArray()
	var primitives := []
	for surface in block.mesh.get_surface_count():
		var arrays := block.mesh.surface_get_arrays(surface)
		var positions: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
		var normals = arrays[Mesh.ARRAY_NORMAL]
		var uvs = arrays[Mesh.ARRAY_TEX_UV]
		var indices = arrays[Mesh.ARRAY_INDEX]
		var attributes := []
		attributes.append(_attribute(bytes, "position", "vec3", positions.size(), positions.to_byte_array(), uri))
		if normals is PackedVector3Array and normals.size() == positions.size():
			attributes.append(_attribute(bytes, "normal", "vec3", positions.size(), normals.to_byte_array(), uri))
		if uvs is PackedVector2Array and uvs.size() == positions.size():
			var texcoord := _attribute(bytes, "texCoord", "vec2", positions.size(), uvs.to_byte_array(), uri)
			texcoord["semantic"]["set"] = 0
			attributes.append(texcoord)
		var colors = arrays[Mesh.ARRAY_COLOR]
		if colors is PackedColorArray and colors.size() == positions.size():
			var floats := PackedFloat32Array()
			floats.resize(colors.size() * 4)
			for i in colors.size():
				floats[i * 4] = colors[i].r
				floats[i * 4 + 1] = colors[i].g
				floats[i * 4 + 2] = colors[i].b
				floats[i * 4 + 3] = colors[i].a
			var color := _attribute(bytes, "color", "vec4", positions.size(), floats.to_byte_array(), uri)
			color["semantic"]["set"] = 0
			attributes.append(color)
		var index_array := PackedInt32Array()
		if indices is PackedInt32Array and not indices.is_empty():
			index_array = indices
		else:
			index_array.resize(positions.size())
			for i in positions.size():
				index_array[i] = i
		var offset := bytes.size()
		var index_bytes := index_array.to_byte_array()
		bytes.append_array(index_bytes)
		var primitive := {
			"topology": "triangles",
			"attributes": attributes,
			"indices": {"componentType": "u32", "count": index_array.size(), "data": {"uri": uri, "byteOffset": offset, "byteLength": index_bytes.size()}},
		}
		var surface_id := mat_id
		if surface < node.surface_materials.size() and node.surface_materials[surface] != null:
			surface_id = material_id(node.surface_materials[surface])
		if surface_id != "":
			primitive["material"] = surface_id
		primitives.append(primitive)
	entry["primitives"] = primitives
	entry["provenance"] = {"sourceAssetId": "mesh:" + block.uid, "sourceNode": block.uid}
	_files[uri] = bytes


func _attribute(bytes: PackedByteArray, kind: String, element: String, count: int, data: PackedByteArray, uri: String) -> Dictionary:
	var offset := bytes.size()
	bytes.append_array(data)
	return {
		"semantic": {"kind": kind},
		"componentType": "f32",
		"elementType": element,
		"count": count,
		"data": {"uri": uri, "byteOffset": offset, "byteLength": data.size()},
	}


func _register_image(texture: Texture2D) -> int:
	if _image_index.has(texture):
		return _image_index[texture]
	_images.append(texture)
	_image_index[texture] = _images.size() - 1
	return _images.size() - 1


func _cloner(node: SKCloner) -> Dictionary:
	var resolve := func(path): return _resolve_uid(node, path)
	var cloner: Dictionary = node.param_schema().nested(node.param_values(), resolve).get("cloner", {})
	var sources := []
	if node.sources.is_empty():
		for child in node.get_children():
			if child is Node3D and (_kind_of.get(child) == "mesh" or _kind_of.get(child) == "group"):
				sources.append(_uid_of[child])
	else:
		for path in node.sources:
			var uid = _resolve_uid(node, path)
			if uid != null:
				sources.append(uid)
	var refs := []
	for ref in node.effectors:
		if ref == null:
			continue
		var uid = _resolve_uid(node, ref.node)
		if uid != null:
			refs.append({"type": "ref", "node": uid, "enabled": ref.enabled})
	var distribution: Dictionary = cloner.get("distribution", {})
	distribution["mode"] = node.mode
	cloner["distribution"] = distribution
	cloner["sources"] = sources
	cloner["select"] = node.select
	cloner["seed"] = node.seed
	cloner["effectors"] = refs
	var id: String = _id_of[node]
	return {
		"id": id,
		"uuid": uid_of(node),
		"name": String(node.name),
		"kind": "cloner",
		"premise": "F",
		"rules": "",
		"contextIgnore": "",
		"growth": 5,
		"values": {"angle": 25.7, "move": 0.12, "scale": 0.02, "tropism": 0.05, "randomness": 0, "seed": 1337, "moveMultiplier": 0.9, "angleMultiplier": 1, "scaleMultiplier": 0.8, "growAngle": true, "growScale": true, "growMove": true},
		"curve": {"type": "catmull_rom", "subdivisions": 4, "tension": 0.5},
		"render": {"mode": "sweep", "radial": 6, "capEnds": true, "capStyle": "flat", "start": 0, "end": 1, "offset": 0},
		"cloner": cloner,
	}


func _lsystem(node: SKLSystem) -> Dictionary:
	return {
		"id": _id_of[node],
		"uuid": uid_of(node),
		"name": String(node.name),
		"kind": "lsystem",
		"premise": node.premise,
		"rules": node.rules,
		"contextIgnore": node.contextIgnore,
		"growth": node.growth,
		"values": node.values,
		"params": node.params,
		"curve": node.curve,
		"render": node.render,
		"modules": node.modules,
		"pens": node.pens,
		"pulse": node.pulse,
	}


func _effector(node: SKEffector) -> Dictionary:
	var resolve := func(path): return _resolve_uid(node, path)
	var params: Dictionary = node.param_schema().nested(node.param_values(), resolve).get("params", {})
	params["type"] = node.type
	var refs := []
	for ref in node.fields:
		if ref == null:
			continue
		var uid = _resolve_uid(node, ref.node)
		if uid != null:
			refs.append({"kind": "field", "node": uid, "enabled": ref.enabled, "opacity": ref.opacity, "blend": ref.blend, "value": ref.value, "color": ref.color, "direction": ref.direction})
	return {
		"id": _id_of[node],
		"uuid": uid_of(node),
		"name": String(node.name),
		"params": params,
		"fields": refs,
		"clampFields": node.clamp_fields,
		"color": {"mode": node.color_mode, "blending": node.color_blending},
	}


func _field(node: SKField) -> Dictionary:
	var shape: Dictionary = node.param_schema().nested(node.param_values()).get("shape", {})
	shape["type"] = node.shape_type
	var remap := node.remap if node.remap != null else SKRemap.new()
	var remap_out := {
		"enabled": remap.enabled,
		"strength": remap.strength,
		"invert": remap.invert,
		"innerOffset": remap.innerOffset,
		"min": remap.min,
		"max": remap.max,
		"minMaxMode": remap.minMaxMode,
		"clampMin": remap.clampMin,
		"clampMax": remap.clampMax,
		"multiplier": remap.multiplier,
		"contour": {"mode": "none"},
	}
	if not remap.contour_points.is_empty():
		remap_out["contour"] = {"mode": "curve", "curve": {"points": _explicit_points(remap.contour_points)}}
	elif remap.contour != null and remap.contour.point_count > 0:
		remap_out["contour"] = {"mode": "curve", "curve": {"points": _curve_points(remap.contour)}}
	return {
		"id": _id_of[node],
		"uuid": uid_of(node),
		"name": String(node.name),
		"shape": shape,
		"remap": remap_out,
		"clipToShape": node.clip_to_shape,
		"colorRemap": {"mode": "none", "color": [1, 1, 1], "gradient": {"stops": [{"position": 0, "color": [0, 0, 0]}, {"position": 1, "color": [1, 1, 1]}], "interpolation": "smooth"}},
		"direction": {"length": "useValue", "scale": 1, "invert": false},
	}


func _explicit_points(source: Array) -> Array:
	var points := []
	for item in source:
		if not item is Dictionary:
			continue
		var point := {"x": float(item.get("x", 0.0)), "y": float(item.get("y", 0.0)), "interpolation": String(item.get("interpolation", "bezier"))}
		for key in ["tangentIn", "tangentOut"]:
			if item.has(key):
				var pair: Array = Array(item[key])
				point[key] = [float(pair[0]), float(pair[1])]
		points.append(point)
	return points


func _curve_points(curve: Curve) -> Array:
	var points := []
	var count := curve.point_count
	for i in count:
		var position := curve.get_point_position(i)
		var point := {"x": position.x, "y": position.y}
		var linear_out := curve.get_point_right_mode(i) == Curve.TANGENT_LINEAR
		point["interpolation"] = "linear" if linear_out else "bezier"
		if i + 1 < count and not linear_out:
			var dx := (curve.get_point_position(i + 1).x - position.x) / 3.0
			point["tangentOut"] = [dx, curve.get_point_right_tangent(i) * dx]
		if i > 0 and curve.get_point_left_mode(i) != Curve.TANGENT_LINEAR:
			var dx := -(position.x - curve.get_point_position(i - 1).x) / 3.0
			point["tangentIn"] = [dx, curve.get_point_left_tangent(i) * dx]
		points.append(point)
	return points


func _light(node: SKLight) -> Dictionary:
	var out := {
		"id": _id_of[node],
		"name": String(node.name),
		"lightType": node.lightType,
		"color": SKUtil.rgb(node.color),
		"intensity": node.intensity,
	}
	if node.castShadows != (node.lightType == "directional"):
		out["castShadows"] = node.castShadows
	if node.lightType != "directional":
		out["range"] = node.range
	if node.lightType == "spot":
		out["innerConeAngle"] = node.innerConeAngle
		out["outerConeAngle"] = node.outerConeAngle
	return out


func _camera(node: Camera3D) -> Dictionary:
	var out := {
		"id": _id_of[node],
		"name": String(node.name),
		"kind": "perspective",
		"yfov": deg_to_rad(node.fov),
		"znear": node.near,
		"zfar": node.far,
	}
	if node is SKCamera:
		var extra := node as SKCamera
		if not is_equal_approx(extra.aperture, 16.0):
			out["aperture"] = extra.aperture
		var focus = _resolve_uid(node, extra.focusTarget)
		if focus != null:
			out["focusTarget"] = focus
	return out


func _deformer(node: SKDeformer) -> Dictionary:
	var params: Dictionary = node.param_schema().nested(node.param_values()).get("params", {})
	params["type"] = "bend"
	return {"id": _id_of[node], "uuid": uid_of(node), "name": String(node.name), "enabled": node.param_values().get("params/enabled", true), "params": params}


func _manifest(scene: Node3D) -> Dictionary:
	var player := _find_player(scene)
	var timelines := _timelines.build(self, player)
	_keep_rotation_orders(timelines)
	var clip_ids := _timelines.clip_ids
	var layers := []
	var bindings := []
	var events := []
	var binding_nodes := {}
	var environments := []
	var render_settings := {}
	var graph := {}
	var camera_id := ""
	var sk := scene as SKScene
	if sk != null:
		for binding in sk.bindings:
			if binding != null:
				bindings.append(binding.manifest())
		for event in sk.events:
			if event != null:
				events.append(event.manifest())
		for layer in sk.state_machine:
			if layer != null:
				layers.append(layer.manifest(clip_ids))
		if sk.bindings_graph != null:
			for node in sk.bindings_graph.nodes:
				if node != null and node.id != "":
					binding_nodes[node.id] = node.manifest_node(func(graph_node): return _graph_pointer(scene, graph_node))
			graph = {"nodes": binding_nodes}
		var environment: SKEnvironment = sk.environment if sk.environment != null else SKEnvironment.new()
		environments = environment.manifest(_copies)
		var render: SKRenderSettings = sk.render if sk.render != null else SKRenderSettings.new()
		render_settings = render.manifest()
		var camera = scene.get_node_or_null(sk.active_camera)
		if camera != null and _id_of.has(camera):
			camera_id = _id_of[camera]
	if camera_id == "" and not _cameras.is_empty():
		camera_id = _cameras[0].id
	var texture_entries := []
	var texture_sources := []
	for i in _images.size():
		var texture := _images[i]
		var base := texture.resource_path.get_file().get_basename() if texture.resource_path != "" else ""
		if base == "":
			base = "texture"
		texture_sources.append({"uri": "assets/textures/%s_%d.png" % [SKUtil.id_safe(base), i], "mimeType": "image/png"})
		texture_entries.append({"source": i, "sampler": 0})
	var manifest := {
		"manifestVersion": MANIFEST_VERSION,
		"id": SKUtil.uuid_from("scene/" + String(scene.name)),
		"name": String(scene.name),
		"bindings": bindings,
		"dataBindings": [],
		"events": events,
		"scene": {
			"stateMachines": [{"id": "main", "name": "Main", "states": [], "transitions": [], "initialStateId": "entry", "layers": layers}],
			"environments": environments,
		},
		"timelines": timelines,
		"materialOverrides": _materials,
		"images": texture_sources,
		"textures": texture_entries,
		"lights": _lights,
		"nodes": _nodes,
		"cameras": _cameras,
		"datablocks": _datablocks,
		"generators": _generators,
		"effectors": _effectors,
		"fields": _fields,
		"deformers": _deformers,
		"activeCamera": camera_id,
		"renderSettings": render_settings,
		"projectSettings": {},
		"meta": {},
		"bakedClips": [],
		"samplers": [],
		"listeners": [],
		"scenekitRuntimeVersion": "0.78.0",
	}
	if not graph.is_empty():
		manifest["bindingsGraph"] = graph
	return manifest


func _find_player(scene: Node3D) -> AnimationPlayer:
	var sk := scene as SKScene
	if sk != null and String(sk.animation_player) != "":
		var node := scene.get_node_or_null(sk.animation_player)
		if node is AnimationPlayer:
			return node as AnimationPlayer
	for child in scene.get_children():
		if child is AnimationPlayer:
			return child as AnimationPlayer
	return null


func _graph_pointer(scene: Node3D, graph_node: SKGraphNode) -> String:
	if graph_node.pointer != "":
		return graph_node.pointer
	var target: Node = scene if String(graph_node.target) == "." else scene.get_node_or_null(graph_node.target)
	if target == null:
		_warn("graph node %s: target %s does not resolve" % [graph_node.id, graph_node.target])
		return ""
	var resource_name := graph_node.target_resource
	if resource_name == "":
		var pointer := pointer_for(target)
		if pointer == "":
			_warn("graph node %s: target %s is not an exported node" % [graph_node.id, graph_node.target])
		return pointer
	var held: Variant = target.get(resource_name)
	if target == scene and resource_name == "render":
		return "/render_settings"
	if held is SKMaterial:
		if not _material_ids.has(held):
			_warn("graph node %s: material on %s is not used by any exported mesh" % [graph_node.id, target.name])
			return ""
		return "/materialOverrides/" + _material_ids[held]
	if held is SKDatablock:
		return "/datablocks/" + (held as SKDatablock).uid
	if held is SKRemap and _kind_of.get(target) == "field":
		return pointer_for(target)
	_warn("graph node %s: cannot resolve resource '%s' on %s" % [graph_node.id, resource_name, target.name])
	return ""


func _scrub_manifest(manifest: Dictionary, clip_name: String) -> void:
	var clip_id: String = _timelines.clip_ids.get(clip_name, "")
	if clip_id == "":
		return
	var bindings: Array = manifest.bindings
	bindings.append({"id": SCRUB_BINDING, "uuid": SKUtil.uuid_from("binding/" + SCRUB_BINDING), "kind": "number", "default": {"kind": "number", "value": 0.0}, "options": []})
	var layer := {
		"id": SCRUB_LAYER,
		"name": SCRUB_LAYER,
		"states": [{
			"id": "scrub",
			"uuid": SKUtil.uuid_from("state/__scrub"),
			"name": "scrub",
			"clipRef": clip_id,
			"speed": 1.0,
			"loopMode": "oneShot",
			"propertyValues": {},
			"timeSource": {"kind": "expression", "ast": "clamp(bindings.%s, 0, 1)" % SCRUB_BINDING},
		}],
		"transitions": [],
		"initialStateId": "scrub",
		"weight": 1.0,
		"blendMode": "override",
		"rules": [],
	}
	manifest.scene.stateMachines = [{"id": "main", "name": "Main", "states": [], "transitions": [], "initialStateId": "entry", "layers": [layer]}]


func kind_of(node: Object) -> String:
	return _kind_of.get(node, "")


func root_node() -> Node3D:
	return _root


func has_material(material: SKMaterial) -> bool:
	return _material_ids.has(material)


func _check_rest_state(scene: Node3D) -> void:
	var player := _find_player(scene)
	if player == null or player.assigned_animation == "":
		return
	if player.current_animation_position > 0.0001 and String(player.assigned_animation) != "RESET":
		_warn("AnimationPlayer '%s' sits at %.3f s of '%s': animated node and resource properties are exported at their current values, not their rest values. Rewind it to 0 before exporting." % [player.name, player.current_animation_position, player.assigned_animation])


func _keep_rotation_orders(timelines: Array) -> void:
	var animated := {}
	for timeline in timelines:
		for object in timeline.keyedObjects:
			for channel in object.channels:
				if String(channel.property).begins_with("rotation"):
					animated[String(object.target).trim_prefix("/node/")] = true
	for node in _index_of:
		if animated.has(_uid_of[node]):
			var entry := _nodes[_index_of[node]]
			if not entry.has("rotationOrder") and SKUtil.rotation_order(node) != "xyz":
				entry["rotationOrder"] = SKUtil.rotation_order(node)
