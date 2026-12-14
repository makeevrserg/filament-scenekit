@tool
class_name SKCloner
extends SKBlock

const MODES: PackedStringArray = ["grid", "radial", "modules"]

static var _schemas := {}

@export_enum("grid", "radial", "modules") var mode := "grid":
	set(value):
		mode = value
		notify_property_list_changed()
		_changed()
@export_enum("iterate", "random") var select := "iterate"
@export var seed := 0
@export var sources: Array[NodePath] = []
@export var effectors: Array[SKEffectorRef] = []


static func schema_for(distribution: String) -> SKSchema:
	if _schemas.has(distribution):
		return _schemas[distribution]
	var schema := SKSchema.new()
	match distribution:
		"radial":
			schema.i("cloner/distribution/radial_count", 6, "1,100000,1,or_greater", "cloner/distribution/count").f("cloner/distribution/radius", 1.0)
			schema.opt("cloner/distribution/plane", ["xz", "xy", "zy"], "xz").f("cloner/distribution/start", 0.0).f("cloner/distribution/end", 360.0).b("cloner/distribution/align", false)
		"modules":
			schema.s("cloner/distribution/generator", "").add("cloner/distribution/symbols", TYPE_PACKED_STRING_ARRAY, PackedStringArray())
			schema.i("cloner/distribution/modules_count", 1, "1,100000,1,or_greater", "cloner/distribution/count").i("cloner/distribution/seed", 0, "0,16777215,1")
		_:
			schema.vec3i("cloner/distribution/count", Vector3i(1, 1, 1)).vec3("cloner/distribution/size")
	_schemas[distribution] = schema
	return schema


static func schema_all() -> SKSchema:
	if _schemas.has("*"):
		return _schemas["*"]
	var schema := SKSchema.new()
	for distribution in MODES:
		schema.merged(schema_for(distribution))
	_schemas["*"] = schema
	return schema


func _schema() -> SKSchema:
	return schema_for(mode)


func _all() -> SKSchema:
	return schema_all()


func _get_configuration_warnings() -> PackedStringArray:
	var scene := _find_scene()
	if scene != null:
		var cached = scene.cached_node_warnings(self)
		if cached is Array:
			return SKPerfAudit.format_node_warnings(cached as Array)
	return SKPerfAudit.format_node_warnings(SKPerfAudit.audit_cloner(self, scene))
