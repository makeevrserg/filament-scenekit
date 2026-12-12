@tool
class_name SKSphere
extends SKDatablock

@export_range(0.0001, 1000.0, 0.0001, "or_greater") var radius := 0.5:
	set(value):
		radius = value
		emit_changed()
@export_range(3, 128, 1, "or_greater") var segments := 16:
	set(value):
		segments = value
		emit_changed()
@export_enum("standard") var topology := "standard"
