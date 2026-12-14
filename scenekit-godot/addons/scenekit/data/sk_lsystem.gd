@tool
class_name SKLSystem
extends SKBlock

@export_multiline var premise := "F"
@export_multiline var rules := ""
@export var generator_id := ""
@export var contextIgnore := ""
@export_range(0.0, 200.0, 0.01, "or_greater") var growth := 5.0
@export var values: Dictionary = {}
@export var params: Dictionary = {}
@export var curve: Dictionary = {"type": "catmull_rom", "subdivisions": 4, "tension": 0.5}
@export var render: Dictionary = {}
@export var modules: Dictionary = {}
@export var pens: Dictionary = {}
@export var pulse: Dictionary = {}


func _get_configuration_warnings() -> PackedStringArray:
	var scene := _find_scene()
	if scene != null:
		var cached = scene.cached_node_warnings(self)
		if cached is Array:
			return SKPerfAudit.format_node_warnings(cached as Array)
	return SKPerfAudit.format_node_warnings(SKPerfAudit.audit_lsystem(self))
