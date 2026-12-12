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
