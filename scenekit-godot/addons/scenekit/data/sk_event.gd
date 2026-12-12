@tool
class_name SKEvent
extends Resource

@export var id := ""
@export var payload: Dictionary = {}


func manifest() -> Dictionary:
	var fields := []
	for key in payload:
		fields.append({"name": String(key), "kind": String(payload[key])})
	return {"id": id, "uuid": SKUtil.uuid_from("event/" + id), "name": id, "payloadFields": fields}
