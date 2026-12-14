@tool
class_name SKMesh
extends SKBlock

@export var datablock: SKDatablock:
	set(value):
		_rewire(datablock, value)
		datablock = value
		_changed()
@export var material: SKMaterial:
	set(value):
		_rewire(material, value)
		material = value
		_changed()
@export var surface_materials: Array[SKMaterial] = []:
	set(value):
		for old in surface_materials:
			if old != null and old.changed.is_connected(_changed):
				old.changed.disconnect(_changed)
		surface_materials = value
		for current in surface_materials:
			if current != null and not current.changed.is_connected(_changed):
				current.changed.connect(_changed)
		_changed()


func _rewire(old: Resource, current: Resource) -> void:
	if old != null and old.changed.is_connected(_changed):
		old.changed.disconnect(_changed)
	if current != null and not current.changed.is_connected(_changed):
		current.changed.connect(_changed)


func _get_configuration_warnings() -> PackedStringArray:
	var scene := _find_scene()
	if scene != null:
		var cached = scene.cached_node_warnings(self)
		if cached is Array:
			return SKPerfAudit.format_node_warnings(cached as Array)
	return SKPerfAudit.format_node_warnings(SKPerfAudit.audit_mesh(self, scene))
