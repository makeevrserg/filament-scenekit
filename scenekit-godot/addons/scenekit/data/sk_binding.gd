@tool
class_name SKBinding
extends Resource

@export var id := ""
@export_enum("number", "bool", "trigger", "enum") var kind := "number":
	set(value):
		kind = value
		notify_property_list_changed()
@export var default_number := 0.0
@export var default_bool := false
@export var default_text := ""
@export var minimum := 0.0
@export var maximum := 0.0
@export var options := PackedStringArray()
@export_multiline var doc := ""


func _validate_property(property: Dictionary) -> void:
	var hide := {"default_number": "number", "default_bool": "bool", "default_text": "enum"}
	if hide.has(property.name) and hide[property.name] != kind:
		property.usage = PROPERTY_USAGE_NONE
	if (property.name == "minimum" or property.name == "maximum") and kind != "number":
		property.usage = PROPERTY_USAGE_NONE
	if property.name == "options" and kind != "enum":
		property.usage = PROPERTY_USAGE_NONE


func initial_value() -> Variant:
	match kind:
		"bool":
			return default_bool
		"enum":
			return default_text if default_text != "" or options.is_empty() else options[0]
		"trigger":
			return false
	return default_number


func manifest() -> Dictionary:
	var out := {"id": id, "uuid": SKUtil.uuid_from("binding/" + id), "kind": kind, "options": Array(options)}
	match kind:
		"trigger":
			out["default"] = {"kind": "trigger"}
		"bool":
			out["default"] = {"kind": "bool", "value": default_bool}
		"enum":
			out["default"] = {"kind": "enum", "value": initial_value()}
		_:
			out["default"] = {"kind": "number", "value": default_number}
			if minimum != maximum:
				out["min"] = minimum
				out["max"] = maximum
	if doc != "":
		out["doc"] = doc
	return out
