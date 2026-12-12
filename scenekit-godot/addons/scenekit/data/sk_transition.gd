@tool
class_name SKTransition
extends Resource

@export var from_state := ""
@export var to_state := ""
@export var transition_id := ""
@export var when: Array[SKCondition] = []
@export_enum("none", "time", "percent") var exit_time_kind := "none"
@export var exit_time_value := 0.0
@export_range(0.0, 60000.0, 1.0, "or_greater", "suffix:ms") var duration_ms := 0.0
@export var pause_when_exiting := false
@export_enum("linear", "cubic") var interpolation := "linear"
@export var easing := "ease-out"
@export var actions: Array[SKAction] = []


func manifest(layer_id: String) -> Dictionary:
	var id := transition_id if transition_id != "" else "%s_to_%s" % [from_state, to_state]
	var out := {
		"id": id,
		"uuid": SKUtil.uuid_from("transition/%s/%s" % [layer_id, id]),
		"from": from_state,
		"to": to_state,
		"when": when.filter(func(c): return c != null).map(func(c): return c.manifest()),
		"durationMs": duration_ms,
		"pauseWhenExiting": pause_when_exiting,
		"interpolation": interpolation,
		"priority": 0,
		"easing": easing,
	}
	if exit_time_kind != "none":
		out["exitTime"] = {"kind": exit_time_kind, "value": exit_time_value}
	if not actions.is_empty():
		out["actions"] = actions.filter(func(a): return a != null).map(func(a): return a.manifest())
	return out
