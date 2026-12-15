@tool
class_name SKScene
extends Node3D

const DEBOUNCE_MS := 250
const PreviewHudScript := preload("res://addons/scenekit/preview/sk_preview_hud.gd")

@export_node_path("AnimationPlayer") var animation_player: NodePath
@export_node_path("Camera3D") var active_camera: NodePath
@export var bindings: Array[SKBinding] = []:
	set(value):
		bindings = value
		mark_dirty()
@export var events: Array[SKEvent] = []:
	set(value):
		events = value
		mark_dirty()
@export var state_machine: Array[SKLayer] = []:
	set(value):
		state_machine = value
		mark_dirty()
@export var bindings_graph: SKGraph:
	set(value):
		bindings_graph = value
		mark_dirty()
@export var render: SKRenderSettings:
	set(value):
		render = value
		mark_dirty()
@export var environment: SKEnvironment:
	set(value):
		environment = value
		mark_dirty()
@export var materials: Array[SKMaterial] = []:
	set(value):
		materials = value
		notify_property_list_changed()
		mark_dirty()
@export_group("Preview")
@export var preview_enabled := true:
	set(value):
		preview_enabled = value
		if not value and _preview != null:
			_preview.clear()
		mark_dirty()
@export var run_preview_hud := true
@export_enum("state_machine", "animation") var preview_mode := "state_machine":
	set(value):
		preview_mode = value
		mark_dirty()
@export var playing := false
@export var preview_clip := ""
@export_range(0.0, 3600.0, 0.01, "or_greater") var preview_time := 0.0
@export_range(0.0, 8.0, 0.01, "or_greater") var preview_speed := 1.0

var last_warnings := PackedStringArray()
var last_audit := {}
var preview_values := {}
var force_preview := false

var _preview: SKPreview
var _runtime_hud: CanvasLayer
var _dirty := true
var _dirty_at := 0
var _scrub_at := -1.0
var _scrub_clip := ""


func _get_property_list() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for i in materials.size():
		var material := materials[i]
		if material == null:
			continue
		out.append({"name": "material_%d" % i, "type": TYPE_OBJECT, "hint": PROPERTY_HINT_RESOURCE_TYPE, "hint_string": "SKMaterial", "usage": PROPERTY_USAGE_NONE})
		if material.resource_name != "":
			out.append({"name": "material/" + material.resource_name, "type": TYPE_OBJECT, "hint": PROPERTY_HINT_RESOURCE_TYPE, "hint_string": "SKMaterial", "usage": PROPERTY_USAGE_NONE})
	return out


func _get(property: StringName) -> Variant:
	var key := String(property)
	if key.begins_with("material_") and key.substr(9).is_valid_int():
		var index := key.substr(9).to_int()
		return materials[index] if index >= 0 and index < materials.size() else null
	if key.begins_with("material/"):
		var wanted := key.substr(9)
		for material in materials:
			if material != null and material.resource_name == wanted:
				return material
	return null


func _enter_tree() -> void:
	add_to_group("sk_scenes")
	mark_dirty()


func _ready() -> void:
	if Engine.is_editor_hint() or not preview_enabled:
		return
	if DisplayServer.get_name() == "headless":
		return
	force_preview = true
	playing = true
	rebuild_preview()
	if run_preview_hud and _runtime_hud == null:
		_runtime_hud = PreviewHudScript.new()
		_runtime_hud.name = "_SKPreviewHud"
		add_child(_runtime_hud, false, Node.INTERNAL_MODE_FRONT)
		_runtime_hud.attach(self)


func _exit_tree() -> void:
	if _runtime_hud != null and is_instance_valid(_runtime_hud):
		_runtime_hud.queue_free()
		_runtime_hud = null
	if _preview != null:
		_preview.clear()
		_preview = null


func mark_dirty() -> void:
	_dirty = true
	_dirty_at = Time.get_ticks_msec()
	last_audit = {}
	if is_inside_tree() and Engine.is_editor_hint() and not preview_enabled:
		update_configuration_warnings()


func preview_active() -> bool:
	return preview_enabled and (Engine.is_editor_hint() or force_preview) and is_inside_tree()


func _process(delta: float) -> void:
	if not preview_active():
		return
	if _dirty and Time.get_ticks_msec() - _dirty_at >= DEBOUNCE_MS:
		rebuild_preview()
	if _preview == null or not _preview.is_ready:
		return
	if preview_mode == "animation":
		var clip := _current_clip()
		if clip != _scrub_clip:
			mark_dirty()
			return
		var seconds := _scrub_seconds()
		if not is_equal_approx(seconds, _scrub_at):
			_scrub_at = seconds
			_preview.scrub(seconds)
	elif playing:
		_preview.step(delta * preview_speed)


func rebuild_preview() -> bool:
	_dirty = false
	_fix_uids()
	_scrub_clip = _current_clip() if preview_mode == "animation" else ""
	var built := SKExporter.new().build(self, _scrub_clip)
	last_warnings = built.warnings
	last_audit = built.get("audit", {})
	refresh_configuration_warnings()
	if _preview == null:
		_preview = SKPreview.new()
	_seed_values()
	_scrub_at = -1.0
	return _preview.load_built(self, built, _scrub_clip, preview_values)


func cached_node_warnings(node: Node) -> Variant:
	if last_audit.is_empty() or not last_audit.has("by_node"):
		return null
	var by_node: Dictionary = last_audit.by_node
	return by_node.get(node, [])


func _get_configuration_warnings() -> PackedStringArray:
	if last_audit.is_empty():
		last_audit = SKPerfAudit.audit_scene(self)
	var by_node: Dictionary = last_audit.get("by_node", {})
	return SKPerfAudit.format_node_warnings(by_node.get(self, []))


func refresh_configuration_warnings() -> void:
	if not is_inside_tree() or not Engine.is_editor_hint():
		return
	update_configuration_warnings()
	var stack: Array[Node] = [self]
	while not stack.is_empty():
		var node := stack.pop_back()
		for child in node.get_children():
			stack.append(child)
			if child is SKBlock:
				child.update_configuration_warnings()


func preview() -> SKPreview:
	return _preview


func export_now() -> Dictionary:
	return SKExporter.export_scene(self)


func set_preview_value(id: String, value: Variant) -> void:
	preview_values[id] = value
	if _preview != null:
		_preview.set_binding(id, value)
		if not playing:
			_preview.step(0.0)


func fire_trigger(id: String) -> void:
	if _preview != null:
		_preview.fire(id)
		if not playing:
			_preview.step(0.0)


func restart_preview() -> void:
	preview_values.clear()
	if _preview != null:
		_preview.free_camera = false
	if not Engine.is_editor_hint() and preview_active():
		rebuild_preview()
		return
	mark_dirty()
	_dirty_at = 0


func _seed_values() -> void:
	var known := {}
	for binding in bindings:
		if binding == null or binding.id == "" or binding.kind == "trigger":
			continue
		known[binding.id] = true
		if not preview_values.has(binding.id):
			preview_values[binding.id] = binding.initial_value()
	for id in preview_values.keys():
		if not known.has(id):
			preview_values.erase(id)


func _player() -> AnimationPlayer:
	if String(animation_player) != "":
		var node := get_node_or_null(animation_player)
		if node is AnimationPlayer:
			return node as AnimationPlayer
	for child in get_children():
		if child is AnimationPlayer:
			return child as AnimationPlayer
	return null


func _current_clip() -> String:
	if preview_clip != "":
		return preview_clip
	var player := _player()
	if player == null:
		return ""
	if player.assigned_animation != "":
		return String(player.assigned_animation)
	var list := player.get_animation_list()
	for clip in list:
		if String(clip) != "RESET":
			return String(clip)
	return ""


func _scrub_seconds() -> float:
	var player := _player()
	if player != null and preview_clip == "" and player.assigned_animation != "":
		return player.current_animation_position
	return preview_time


func _fix_uids() -> void:
	var seen := {}
	var stack: Array[Node] = [self]
	while not stack.is_empty():
		var node := stack.pop_back()
		for child in node.get_children():
			stack.append(child)
		var block := node as SKBlock
		var camera := node as SKCamera
		if block != null:
			block.ensure_uid()
			if seen.has(block.uid):
				block.uid = SKUtil.new_uuid()
			seen[block.uid] = true
		elif camera != null:
			camera.ensure_uid()
			if seen.has(camera.uid):
				camera.uid = SKUtil.new_uuid()
			seen[camera.uid] = true
