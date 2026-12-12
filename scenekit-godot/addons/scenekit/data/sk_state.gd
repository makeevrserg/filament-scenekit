@tool
class_name SKState
extends Resource

@export var id := ""
@export var title := ""
@export var clip := ""
@export_range(-10.0, 10.0, 0.001, "or_greater", "or_less") var speed := 1.0
@export_enum("loop", "oneShot", "pingPong") var loop_mode := "loop"
@export var time_source := ""
@export var on_enter: Array[SKAction] = []


func manifest(layer_id: String, clip_ids: Dictionary) -> Dictionary:
	var out := {
		"id": id,
		"uuid": SKUtil.uuid_from("state/%s/%s" % [layer_id, id]),
		"name": title if title != "" else id,
		"speed": speed,
		"loopMode": loop_mode,
		"propertyValues": {},
	}
	if clip != "":
		out["clipRef"] = clip_ids.get(clip, SKUtil.id_safe(clip))
	if time_source != "":
		out["timeSource"] = {"kind": "expression", "ast": time_source}
	if not on_enter.is_empty():
		out["onEnter"] = on_enter.filter(func(a): return a != null).map(func(a): return a.manifest())
	return out
