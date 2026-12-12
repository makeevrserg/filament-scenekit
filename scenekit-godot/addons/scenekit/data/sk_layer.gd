@tool
class_name SKLayer
extends Resource

@export var id := ""
@export var display_name := ""
@export_range(0.0, 1.0, 0.001) var weight := 1.0
@export_enum("override", "additive") var blend_mode := "override"
@export var initial_state := ""
@export var states: Array[SKState] = []
@export var transitions: Array[SKTransition] = []


func manifest(clip_ids: Dictionary) -> Dictionary:
	var present := states.filter(func(s): return s != null)
	return {
		"id": id,
		"name": display_name if display_name != "" else id,
		"states": present.map(func(s): return s.manifest(id, clip_ids)),
		"transitions": transitions.filter(func(t): return t != null).map(func(t): return t.manifest(id)),
		"initialStateId": initial_state if initial_state != "" else (present[0].id if not present.is_empty() else ""),
		"weight": weight,
		"blendMode": blend_mode,
		"rules": [],
	}
