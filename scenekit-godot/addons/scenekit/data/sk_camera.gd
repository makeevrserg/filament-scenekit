@tool
class_name SKCamera
extends Camera3D

@export var uid := ""
@export_range(0.1, 64.0, 0.01, "or_greater") var aperture := 16.0
@export var focusTarget: NodePath


func _enter_tree() -> void:
	if uid == "":
		uid = SKUtil.new_uuid()


func ensure_uid() -> void:
	if uid == "":
		uid = SKUtil.new_uuid()
