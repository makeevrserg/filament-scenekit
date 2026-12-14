@tool
class_name SKLight
extends SKBlock

@export_enum("point", "directional", "spot") var lightType := "point":
	set(value):
		lightType = value
		_changed()
@export var color := Color.WHITE:
	set(value):
		color = value
		_changed()
@export_range(0.0, 100000000.0, 1.0, "exp", "or_greater") var intensity := 1000.0:
	set(value):
		intensity = value
		_changed()
@export_range(0.0, 1000000.0, 0.01, "or_greater") var range := 10.0:
	set(value):
		range = value
		_changed()
@export_range(0.0, 3.14159, 0.0001, "radians_as_degrees") var innerConeAngle := 0.0:
	set(value):
		innerConeAngle = value
		_changed()
@export_range(0.0, 3.14159, 0.0001, "radians_as_degrees") var outerConeAngle := 0.7854:
	set(value):
		outerConeAngle = value
		_changed()
@export var castShadows := false:
	set(value):
		castShadows = value
		_changed()


func _get_configuration_warnings() -> PackedStringArray:
	var scene := _find_scene()
	if scene != null:
		var cached = scene.cached_node_warnings(self)
		if cached is Array:
			return SKPerfAudit.format_node_warnings(cached as Array)
	return SKPerfAudit.format_node_warnings(SKPerfAudit.audit_light(self))
