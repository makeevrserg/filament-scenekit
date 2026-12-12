@tool
class_name SKRemap
extends Resource

@export var enabled := true:
	set(value):
		enabled = value
		emit_changed()
@export_range(0.0, 1.0, 0.001, "or_greater") var strength := 1.0:
	set(value):
		strength = value
		emit_changed()
@export var invert := false:
	set(value):
		invert = value
		emit_changed()
@export_range(0.0, 1.0, 0.001) var innerOffset := 0.0:
	set(value):
		innerOffset = value
		emit_changed()
@export_range(-100.0, 100.0, 0.001, "or_greater", "or_less") var min := 0.0:
	set(value):
		min = value
		emit_changed()
@export_range(-100.0, 100.0, 0.001, "or_greater", "or_less") var max := 1.0:
	set(value):
		max = value
		emit_changed()
@export var minMaxMode := "remap"
@export var clampMin := false:
	set(value):
		clampMin = value
		emit_changed()
@export var clampMax := false:
	set(value):
		clampMax = value
		emit_changed()
@export_range(-100.0, 100.0, 0.001, "or_greater", "or_less") var multiplier := 1.0:
	set(value):
		multiplier = value
		emit_changed()
@export var contour: Curve:
	set(value):
		contour = value
		emit_changed()
@export var contour_points: Array = []:
	set(value):
		contour_points = value
		emit_changed()
