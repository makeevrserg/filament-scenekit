@tool
class_name SKParamResource
extends Resource

@export var uid := ""

var _vals := {}


func _schema() -> SKSchema:
	return null


func _all() -> SKSchema:
	return null


func _store_defaults() -> bool:
	return true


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


func _read(name: String) -> Variant:
	if _vals.has(name):
		return _vals[name]
	var schema := _schema()
	if schema != null and schema.index.has(name):
		return schema.default_of(name)
	return null


func _assign(name: String, value: Variant) -> bool:
	var all := _all()
	if all == null or not all.index.has(name):
		return false
	_vals[name] = SKSchema.coerce(all.index[name].type, value)
	emit_changed()
	return true


func _property_can_revert(property: StringName) -> bool:
	var schema := _schema()
	return schema != null and schema.index.has(String(property))


func _property_get_revert(property: StringName) -> Variant:
	var schema := _schema()
	if schema == null:
		return null
	return schema.default_of(String(property))
