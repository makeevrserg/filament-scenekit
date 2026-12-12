@tool
class_name SKEffector
extends SKBlock

const TYPES: PackedStringArray = ["plain", "random", "attract", "pushApart", "curl", "step"]

static var _schemas := {}

@export_enum("plain", "random", "attract", "pushApart", "curl", "step") var type := "plain":
	set(value):
		type = value
		notify_property_list_changed()
		_changed()
@export var fields: Array[SKFieldRef] = []
@export var clamp_fields := true
@export var color_mode := "off"
@export var color_blending := "mix"


static func schema_for(effector_type: String) -> SKSchema:
	if _schemas.has(effector_type):
		return _schemas[effector_type]
	var schema := SKSchema.new()
	match effector_type:
		"plain", "step":
			_plain(schema)
		"random":
			_plain(schema)
			schema.f("params/noise/scale", 1.0).f("params/noise/evolution", 0.0).i("params/noise/octaves", 1, "1,8,1").i("params/noise/loopCells", 1, "1,16,1")
		"attract":
			schema.f("params/strength", 1.0).vec3("params/point").node("params/target").f("params/spread", 0.0)
		"pushApart":
			schema.opt("params/mode", ["fromTarget"], "fromTarget").f("params/strength", 1.0).f("params/distance", 0.5).vec3("params/point").node("params/target")
		"curl":
			schema.opt("params/mode", ["stream", "loop", "fromTarget"], "stream").f("params/scale", 1.0).i("params/seed", 0, "0,1000000,1").i("params/octaves", 1, "1,8,1")
			schema.f("params/roughness", 0.0).f("params/travel", 1.0).f("params/loopPeriod", 5.0).f("params/timeScale", 1.0)
			schema.opt("params/drive", ["auto", "manual"], "auto").f("params/phase", 0.0).i("params/lapsMin", 1, "0,64,1").i("params/lapsMax", 1, "0,64,1")
			schema.f("params/follow", 1.0).f("params/align", 0.0).opt("params/alignAxis", ["+x", "-x", "+y", "-y", "+z", "-z"], "+y")
			schema.f("params/life", 1.0).f("params/birthSpread", 1.0).f("params/fadeIn", 0.0).f("params/fadeOut", 0.0).f("params/phaseSpread", 1.0)
		_:
			_plain(schema)
	_schemas[effector_type] = schema
	return schema


static func schema_all() -> SKSchema:
	if _schemas.has("*"):
		return _schemas["*"]
	var schema := SKSchema.new()
	for effector_type in TYPES:
		schema.merged(schema_for(effector_type))
	_schemas["*"] = schema
	return schema


static func _plain(schema: SKSchema) -> void:
	schema.f("params/strength", 1.0).vec3("params/position").vec3("params/rotation").f("params/scale", 0.0)


func _schema() -> SKSchema:
	return schema_for(type)


func _all() -> SKSchema:
	return schema_all()
