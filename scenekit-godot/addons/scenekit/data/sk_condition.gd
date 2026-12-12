@tool
class_name SKCondition
extends Resource

@export_enum("fired", "comparison", "expression") var kind := "comparison"
@export var binding := ""
@export_enum("eq", "ne", "lt", "lte", "gt", "gte") var op := "eq"
@export_enum("number", "bool", "enum") var value_kind := "bool"
@export var value_number := 0.0
@export var value_bool := true
@export var value_text := ""
@export var expression := ""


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
		"fired":
			return {"kind": kind, "bindingId": binding}
		"expression":
			return {"kind": kind, "ast": expression}
	return {"kind": kind, "bindingId": binding, "op": op, "value": SKTypedValue.manifest(value_kind, value_number, value_bool, value_text)}
