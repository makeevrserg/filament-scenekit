@tool
class_name SKDeformer
extends SKBlock

static var _schema_cache: SKSchema


static func schema_for_bend() -> SKSchema:
	if _schema_cache == null:
		_schema_cache = SKSchema.new()
		_schema_cache.b("params/enabled", true, "enabled").vec3("params/size", Vector3(8, 8, 8)).opt("params/alignment", ["posX", "negX", "posY", "negY", "posZ", "negZ"], "posY")
		_schema_cache.opt("params/mode", ["limited", "unlimited"], "limited").f("params/strength", 0.0).f("params/angle", 0.0).b("params/keepLength", true).opt("params/origin", ["bottom", "center", "top"], "bottom")
	return _schema_cache


func _schema() -> SKSchema:
	return schema_for_bend()


func _all() -> SKSchema:
	return schema_for_bend()
