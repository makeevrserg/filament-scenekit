@tool
class_name SKImportedMesh
extends SKDatablock

@export var mesh: Mesh:
	set(value):
		mesh = value
		emit_changed()
