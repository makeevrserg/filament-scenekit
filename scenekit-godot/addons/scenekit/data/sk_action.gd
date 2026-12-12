@tool
class_name SKAction
extends Resource

@export_enum("viewModelChange", "reportEvent", "fireTrigger") var kind := "viewModelChange"
@export var binding := ""
@export var event := ""
@export_enum("number", "bool", "enum") var value_kind := "number"
@export var value_number := 0.0
@export var value_bool := false
@export var value_text := ""


func _set(property: StringName, value: Variant) -> bool:
	if property != &"value":
		return false
	value_kind = SKTypedValue.legacy_kind(value)
	match value_kind:
		"bool":
			value_bool = value
		"number":
			value_number = float(value)
		_:
			value_text = String(value)
	return true


func _get(property: StringName) -> Variant:
	if property != &"value":
		return null
	match value_kind:
		"bool":
			return value_bool
		"number":
			return value_number
	return value_text


func manifest() -> Dictionary:
	match kind:
		"reportEvent":
			return {"kind": kind, "event_id": event}
		"fireTrigger":
			return {"kind": kind, "binding_id": binding}
	return {"kind": kind, "binding_id": binding, "value": SKTypedValue.manifest(value_kind, value_number, value_bool, value_text)}
