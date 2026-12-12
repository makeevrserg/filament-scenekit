@tool
class_name SKField
extends SKBlock

const SHAPES: PackedStringArray = ["sphere", "linear", "random"]

static var _schemas := {}

@export_enum("sphere", "linear", "random") var shape_type := "sphere":
	set(value):
		shape_type = value
		notify_property_list_changed()
		_changed()
@export var remap: SKRemap
@export var clip_to_shape := false


static func schema_for(shape: String) -> SKSchema:
	if _schemas.has(shape):
		return _schemas[shape]
	var schema := SKSchema.new()
	match shape:
		"linear":
			schema.f("shape/length", 1.0).opt("shape/axis", ["x", "y", "z"], "x").s("shape/space", "field")
		"random":
			schema.opt("shape/randomMode", ["random", "noise"], "noise").i("shape/seed", 123456, "0,16777215,1").f("shape/scale", 1.0).vec3("shape/relativeScale", Vector3(100, 100, 100))
			schema.f("shape/animationSpeed", 0.0).f("shape/loopPeriod", 0.0).opt("shape/drive", ["auto", "manual"], "auto").f("shape/phase", 0.0).f("shape/timeScale", 0.01)
			schema.s("shape/space", "field").b("shape/randomizedSamplePositions", false).i("shape/samplePositionSeed", 123456, "0,16777215,1")
			schema.f("shape/colorShift", 10.0).s("shape/colorAlpha", "none")
			schema.s("shape/noise/type", "perlin").i("shape/noise/octaves", 1, "1,16,1").f("shape/noise/omega", 1.0).f("shape/noise/lacunarity", 2.0).f("shape/noise/distortion", 1.5)
			schema.f("shape/noise/sharpness", 8.0).f("shape/noise/frequency", 1.0).f("shape/noise/variance", 1.0).f("shape/noise/offset", 1.0).f("shape/noise/gain", 2.0)
			schema.f("shape/noise/density", 0.7).f("shape/noise/radius", 0.7).f("shape/noise/softness", 0.5)
		_:
			schema.f("shape/radius", 1.0)
	_schemas[shape] = schema
	return schema


static func schema_all() -> SKSchema:
	if _schemas.has("*"):
		return _schemas["*"]
	var schema := SKSchema.new()
	for shape in SHAPES:
		schema.merged(schema_for(shape))
	_schemas["*"] = schema
	return schema


func _schema() -> SKSchema:
	return schema_for(shape_type)


func _all() -> SKSchema:
	return schema_all()
