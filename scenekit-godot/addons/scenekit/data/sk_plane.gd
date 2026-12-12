@tool
class_name SKPlane
extends SKDatablock

@export var size := Vector2(1.0, 1.0):
	set(value):
		size = value
		emit_changed()
@export var segments := Vector2i(1, 1):
	set(value):
		segments = value
		emit_changed()
@export_enum("posY", "negY", "posX", "negX", "posZ", "negZ") var orientation := "posY":
	set(value):
		orientation = value
		emit_changed()
