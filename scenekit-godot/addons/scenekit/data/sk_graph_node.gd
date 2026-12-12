@tool
class_name SKGraphNode
extends SKParamResource

const TYPES: PackedStringArray = [
	"input", "value", "result", "formula", "range", "math", "mix", "steps", "compare", "threshold", "switch", "counter", "toggle", "smooth", "property",
]

static var _schemas := {}

@export var id := ""
@export_enum("input", "value", "result", "formula", "range", "math", "mix", "steps", "compare", "threshold", "switch", "counter", "toggle", "smooth", "property") var type := "value":
	set(value):
		type = value
		notify_property_list_changed()
		emit_changed()
@export var binding := ""
@export var links: Dictionary = {}
@export var target: NodePath
@export var target_resource := ""
@export var pointer := ""
@export var ports := PackedStringArray()


static func schema_for(node_type: String) -> SKSchema:
	if _schemas.has(node_type):
		return _schemas[node_type]
	var schema := SKSchema.new()
	match node_type:
		"value":
			schema.f("value", 0.0)
		"formula":
			schema.s("expression", "").opt("output", ["number", "bool"], "number")
		"range":
			schema.f("inMin", 0.0).f("inMax", 1.0).f("outMin", 0.0).f("outMax", 1.0).f("outputMin", 0.0).f("outputMax", 1.0).b("clamp", false)
		"math":
			schema.opt("op", ["add", "sub", "mul", "div", "min", "max", "abs", "pow"], "add").f("a", 0.0).f("b", 0.0)
		"mix":
			schema.f("a", 0.0).f("b", 1.0).f("t", 0.5)
		"steps":
			schema.f("steps", 4.0)
		"compare":
			schema.opt("op", ["ge", "gt", "le", "lt"], "ge").f("a", 0.0).f("b", 0.0)
		"threshold":
			schema.f("threshold", 0.5)
		"switch":
			schema.b("condition", false).f("on", 1.0).f("off", 0.0)
		"smooth":
			schema.opt("mode", ["tween", "spring", "stepped"], "tween").f("duration", 1.0).f("stiffness", 100.0).f("damping", 10.0).f("mass", 1.0).f("steps", 4.0)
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


func _read(key: String) -> Variant:
	if key.begins_with("inputs/"):
		key = key.substr(7)
	if _vals.has(key):
		return _vals[key]
	var schema := schema_for(type)
	return schema.default_of(key) if schema.index.has(key) else null


func _assign(key: String, value: Variant) -> bool:
	if key.begins_with("inputs/"):
		key = key.substr(7)
	var all := schema_all()
	if not all.index.has(key):
		return false
	_vals[key] = SKSchema.coerce(all.index[key].type, value)
	emit_changed()
	return true


func _schema() -> SKSchema:
	return schema_for(type)


func _all() -> SKSchema:
	return schema_all()


func manifest_node(resolve_target: Callable) -> Dictionary:
	var out := {"type": type, "version": 1}
	if type == "input":
		out["input"] = binding
	else:
		var inputs := schema_for(type).nested(_vals, Callable(), true)
		if not inputs.is_empty():
			out["inputs"] = inputs
	var wired := {}
	for port in links:
		var text := String(links[port])
		if text == "":
			continue
		var split := text.split(".", true, 1)
		wired[String(port)] = {"node": split[0], "port": split[1] if split.size() > 1 else "out"}
	if not wired.is_empty():
		out["links"] = wired
	if type == "property":
		out["target"] = resolve_target.call(self)
		var list := Array(ports)
		for port in wired:
			if not list.has(port):
				list.append(port)
		if out["target"] == "/render_settings":
			var renamed := {}
			for port in wired:
				renamed[SKUtil.snake_path(port)] = wired[port]
			if not renamed.is_empty():
				out["links"] = renamed
			list = list.map(func(port): return SKUtil.snake_path(port))
		out["ports"] = list
	return out
