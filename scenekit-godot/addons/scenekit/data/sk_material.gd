@tool
class_name SKMaterial
extends Resource

@export var uid := ""
@export var material_id := ""
@export_enum("lit", "unlit") var materialType := "lit":
	set(value):
		materialType = value
		emit_changed()
@export var baseColor := Color.WHITE:
	set(value):
		baseColor = value
		emit_changed()
@export_range(0.0, 1.0, 0.001) var metallic := 0.0:
	set(value):
		metallic = value
		emit_changed()
@export_range(0.0, 1.0, 0.001) var roughness := 0.5:
	set(value):
		roughness = value
		emit_changed()
@export_color_no_alpha var emissive := Color.BLACK:
	set(value):
		emissive = value
		emit_changed()
@export_range(0.0, 100000.0, 0.01, "or_greater") var emissiveStrength := 1.0:
	set(value):
		emissiveStrength = value
		emit_changed()
@export_enum("opaque", "blend", "add") var alphaMode := "opaque":
	set(value):
		alphaMode = value
		emit_changed()
@export var doubleSided := false:
	set(value):
		doubleSided = value
		emit_changed()
@export_group("Rim")
@export var useRim := false:
	set(value):
		useRim = value
		emit_changed()
@export_color_no_alpha var rimColor := Color(0.1, 0.2, 0.45):
	set(value):
		rimColor = value
		emit_changed()
@export_range(0.0, 16.0, 0.01, "or_greater") var rimPower := 3.0:
	set(value):
		rimPower = value
		emit_changed()
@export_group("Diffuse transmission")
@export var useDiffuseTransmission := false:
	set(value):
		useDiffuseTransmission = value
		emit_changed()
@export_range(0.0, 1.0, 0.001) var diffuseTransmission := 0.0:
	set(value):
		diffuseTransmission = value
		emit_changed()
@export_color_no_alpha var diffuseTransmissionColor := Color.WHITE:
	set(value):
		diffuseTransmissionColor = value
		emit_changed()
@export_group("Transmission and bump")
@export_range(0.0, 1.0, 0.001) var transmission := 0.0:
	set(value):
		transmission = value
		emit_changed()
@export_range(-10.0, 10.0, 0.001, "or_greater", "or_less") var bumpHeight := 0.0:
	set(value):
		bumpHeight = value
		emit_changed()
@export_group("Graph")
@export var link_baseColor := "":
	set(value):
		link_baseColor = value
		emit_changed()
@export var link_emissive := "":
	set(value):
		link_emissive = value
		emit_changed()
@export var link_opacity := "":
	set(value):
		link_opacity = value
		emit_changed()
@export var link_bump := "":
	set(value):
		link_bump = value
		emit_changed()
@export var nodes: Array[SKMatNode] = []:
	set(value):
		for node in nodes:
			if node != null and node.changed.is_connected(emit_changed):
				node.changed.disconnect(emit_changed)
		nodes = value
		for node in nodes:
			if node != null and not node.changed.is_connected(emit_changed):
				node.changed.connect(emit_changed)
		emit_changed()


func ensure_uid() -> void:
	if uid == "":
		uid = SKUtil.new_uuid()


func node_by_id(node_id: String) -> SKMatNode:
	for node in nodes:
		if node != null and node.id == node_id:
			return node
	return null


func _get_property_list() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for node in nodes:
		if node == null or node.id == "":
			continue
		for entry in SKMatNode.schema_for(node.type).entries:
			if entry.type in [TYPE_FLOAT, TYPE_INT, TYPE_BOOL, TYPE_VECTOR3, TYPE_COLOR]:
				out.append({"name": "nodes/%s/inputs/%s" % [node.id, entry.name], "type": entry.type, "hint": entry.hint, "hint_string": entry.hint_string, "usage": PROPERTY_USAGE_EDITOR})
	return out


func _get(property: StringName) -> Variant:
	var parts := String(property).split("/")
	if parts.size() >= 4 and parts[0] == "nodes" and parts[2] == "inputs":
		var node := node_by_id(parts[1])
		if node != null:
			return node.get("inputs/" + "/".join(parts.slice(3)))
	return null


func _set(property: StringName, value: Variant) -> bool:
	var parts := String(property).split("/")
	if parts.size() >= 4 and parts[0] == "nodes" and parts[2] == "inputs":
		var node := node_by_id(parts[1])
		if node != null:
			node.set("inputs/" + "/".join(parts.slice(3)), value)
			return true
	return false


func manifest(manifest_id: String, material_name: String, image_index: Callable) -> Dictionary:
	var out := {
		"id": manifest_id,
		"name": material_name,
		"materialType": materialType,
		"baseColor": SKUtil.rgba(baseColor),
		"metallic": metallic,
		"roughness": roughness,
		"emissive": SKUtil.rgb(emissive),
		"emissiveStrength": emissiveStrength,
		"alphaMode": alphaMode,
		"doubleSided": doubleSided,
	}
	if useDiffuseTransmission:
		out["diffuseTransmission"] = diffuseTransmission
		out["diffuseTransmissionColor"] = SKUtil.rgb(diffuseTransmissionColor)
	if useRim:
		out["rim"] = {"color": SKUtil.rgb(rimColor), "power": rimPower}
	if transmission > 0.0:
		out["transmission"] = transmission
	if link_bump != "":
		out["bumpHeight"] = bumpHeight
	var graph := {}
	for node in nodes:
		if node != null and node.id != "":
			graph[node.id] = node.manifest_node(image_index)
	if not graph.is_empty():
		out["nodes"] = graph
		var slots := {}
		for pair in [["baseColor", link_baseColor], ["emissive", link_emissive], ["opacity", link_opacity], ["bump", link_bump]]:
			if String(pair[1]) != "":
				slots[pair[0]] = pair[1]
		if not slots.is_empty():
			out["links"] = slots
	return out
