@tool
class_name SKDatablock
extends Resource

@export var uid := ""


func ensure_uid() -> void:
	if uid == "":
		uid = SKUtil.new_uuid()
