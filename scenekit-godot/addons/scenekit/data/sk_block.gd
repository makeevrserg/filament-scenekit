@tool
class_name SKBlock
extends Node3D

@export var uid := ""

var _vals := {}


func _schema() -> SKSchema:
	return null


func _all() -> SKSchema:
	return null


func _store_defaults() -> bool:
	return true


func _enter_tree() -> void:
	if uid == "":
		uid = SKUtil.new_uuid()


func ensure_uid() -> void:
	if uid == "":
		uid = SKUtil.new_uuid()


func param_values() -> Dictionary:
	return _vals


func param_schema() -> SKSchema:
	return _schema()


func _get_property_list() -> Array[Dictionary]:
	return _property_list()


func _get(property: StringName) -> Variant:
	return _read(String(property))


func _set(property: StringName, value: Variant) -> bool:
	return _assign(String(property), value)


func _property_list() -> Array[Dictionary]:
	var schema := _schema()
	if schema == null:
		return []
	return schema.property_list(_vals, _store_defaults())


func _read(key: String) -> Variant:
	if _vals.has(key):
		return _vals[key]
	var schema := _schema()
	if schema != null and schema.index.has(key):
		return schema.default_of(key)
	return null


func _assign(key: String, value: Variant) -> bool:
	var all := _all()
	if all == null or not all.index.has(key):
		return false
	_vals[key] = SKSchema.coerce(all.index[key].type, value)
	_changed()
	return true


func _property_can_revert(property: StringName) -> bool:
	var schema := _schema()
	return schema != null and schema.index.has(String(property))


func _property_get_revert(property: StringName) -> Variant:
	var schema := _schema()
	if schema == null:
		return null
	return schema.default_of(String(property))


func _find_scene() -> SKScene:
	var parent := get_parent()
	while parent != null:
		if parent is SKScene:
			return parent as SKScene
		parent = parent.get_parent()
	return null


func _get_configuration_warnings() -> PackedStringArray:
	var scene := _find_scene()
	if scene == null:
		return PackedStringArray()
	var by_node: Dictionary = scene.audit().get("by_node", {})
	return SKPerfAudit.format_node_warnings(by_node.get(self, []))


func _changed() -> void:
	var parent := get_parent()
	while parent != null:
		if parent.has_method("mark_dirty"):
			parent.mark_dirty()
			break
		parent = parent.get_parent()
	if is_inside_tree() and Engine.is_editor_hint():
		update_configuration_warnings()
