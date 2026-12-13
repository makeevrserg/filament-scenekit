@tool
class_name SKMatNode
extends SKParamResource

const TYPES: PackedStringArray = [
	"scenekit_color", "scenekit_image", "scenekit_gradient_generator", "scenekit_gradient", "mix", "scenekit_range", "scenekit_color_correction", "scenekit_noise", "scenekit_transform",
]

static var _schemas := {}

@export var id := "":
	set(value):
		id = value
		emit_changed()
@export_enum("scenekit_color", "scenekit_image", "scenekit_gradient_generator", "scenekit_gradient", "mix", "scenekit_range", "scenekit_color_correction", "scenekit_noise", "scenekit_transform") var type := "scenekit_color":
	set(value):
		type = value
		notify_property_list_changed()
		emit_changed()
@export var version := 0
@export var links: Dictionary = {}:
	set(value):
		links = value
		emit_changed()


static func schema_for(node_type: String) -> SKSchema:
	if _schemas.has(node_type):
		return _schemas[node_type]
	var schema := SKSchema.new()
	match node_type:
		"scenekit_image":
			schema.resource("texture", "Texture2D").opt("colorSpace", ["srgb", "linear"], "srgb").opt("aspect", ["stretch", "fit", "fill"], "stretch")
			schema.opt("borderMode", ["wrap", "clamp", "mirror"], "wrap").f("power", 1.0).f("invert", 0.0)
		"scenekit_gradient_generator":
			schema.opt("gradientType", ["linear", "radial", "polygonal"], "linear").opt("repetitionMode", ["clamp", "mirror"], "clamp")
			schema.f("repetition", 1.0).f("gamma", 1.0).f("invert", 0.0).f("polygonSides", 5.0)
		"scenekit_gradient":
			schema.resource("gradient", "Gradient").opt("interpolation", ["linear", "smooth"], "linear", "gradient/interpolation")
		"mix":
			schema.f("mix", 1.0).opt("blend", ["mix", "multiply"], "mix").color("bg").color("fg")
		"scenekit_range":
			schema.f("inputMin", 0.0).f("inputMax", 1.0).f("outputMin", 0.0).f("outputMax", 1.0).b("clamp", false).opt("interpolation", ["linear", "smoothstep"], "linear")
		"scenekit_color_correction":
			schema.f("brightness", 1.0).f("contrast", 0.0).f("gamma", 1.0).f("gain", 1.0).f("exposure", 0.0).f("hue", 0.0).f("saturation", 1.0).f("invert", 0.0).f("mask", 1.0)
		"scenekit_noise":
			schema.opt("noiseType", ["perlin", "turbulence"], "perlin").f("power", 1.0).f("octaves", 1.0).f("omega", 0.5).f("lacunarity", 2.0).f("gamma", 1.0)
			schema.f("contrast", 0.0).f("invert", 0.0).f("seed", 0.0).f("phase", 0.0).f("loopCells", 1.0).f("vertexOctaves", 0.0)
		"scenekit_transform":
			schema.opt("pivot", ["center"], "center").vec3("scale", Vector3.ONE).vec3("rotation").vec3("translation")
		_:
			schema.color("color")
	_schemas[node_type] = schema
	return schema


static func schema_all() -> SKSchema:
	if _schemas.has("*"):
		return _schemas["*"]
	var schema := SKSchema.new()
	for node_type in TYPES:
		schema.merged(schema_for(node_type))
	_schemas["*"] = schema
	return schema


func _store_defaults() -> bool:
	return false


func _property_list() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for entry in schema_for(type).entries:
		var usage := PROPERTY_USAGE_EDITOR
		if _vals.has(entry.name):
			usage |= PROPERTY_USAGE_STORAGE
		out.append({"name": "inputs/" + entry.name, "type": entry.type, "hint": entry.hint, "hint_string": entry.hint_string, "usage": usage})
	return out


func _read(name: String) -> Variant:
	if name.begins_with("inputs/"):
		name = name.substr(7)
	if _vals.has(name):
		return _vals[name]
	var schema := schema_for(type)
	return schema.default_of(name) if schema.index.has(name) else null


func _assign(name: String, value: Variant) -> bool:
	if name.begins_with("inputs/"):
		name = name.substr(7)
	var all := schema_all()
	if not all.index.has(name):
		return false
	_vals[name] = SKSchema.coerce(all.index[name].type, value)
	emit_changed()
	return true


func _schema() -> SKSchema:
	return schema_for(type)


func _all() -> SKSchema:
	return schema_all()


func manifest_node(image_index: Callable) -> Dictionary:
	var inputs := schema_for(type).nested(_vals, Callable(), true)
	var out := {"type": type}
	match type:
		"scenekit_image":
			var texture = _vals.get("texture")
			if texture is Texture2D:
				inputs["texture"] = {"texture": image_index.call(texture)}
		"scenekit_gradient":
			var gradient = _vals.get("gradient")
			var packed: Dictionary = inputs.get("gradient", {})
			if gradient is Gradient:
				packed["stops"] = SKMatNode.gradient_stops(gradient)
				if not packed.has("interpolation"):
					packed["interpolation"] = "linear"
			if packed.is_empty():
				inputs.erase("gradient")
			else:
				inputs["gradient"] = packed
	var node_version := version if version > 0 else int({"scenekit_gradient": 2, "scenekit_noise": 2}.get(type, 0))
	if node_version > 0:
		out["version"] = node_version
	if not inputs.is_empty():
		out["inputs"] = inputs
	var wired := {}
	for port in links:
		if String(links[port]) != "":
			wired[String(port)] = String(links[port])
	if not wired.is_empty():
		out["links"] = wired
	return out


static func gradient_stops(gradient: Gradient) -> Array:
	var stops := []
	if gradient == null:
		return [{"position": 0.0, "color": [0.0, 0.0, 0.0]}, {"position": 1.0, "color": [1.0, 1.0, 1.0]}]
	for i in gradient.get_point_count():
		stops.append({"position": gradient.get_offset(i), "color": SKUtil.rgb(gradient.get_color(i))})
	return stops
