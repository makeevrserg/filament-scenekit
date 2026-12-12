@tool
class_name SKSchema
extends RefCounted

const FLOAT_RANGE := "-1000000,1000000,0.0001,or_greater,or_less"

var entries: Array[Dictionary] = []
var index := {}


func add(name: String, type: int, default: Variant, hint: int = PROPERTY_HINT_NONE, hint_string := "", path := "") -> SKSchema:
	var entry := {"name": name, "type": type, "default": default, "hint": hint, "hint_string": hint_string, "path": path if path != "" else name}
	if not index.has(name):
		entries.append(entry)
		index[name] = entry
	return self


func f(name: String, default: float, range_hint := FLOAT_RANGE, path := "") -> SKSchema:
	return add(name, TYPE_FLOAT, default, PROPERTY_HINT_RANGE, range_hint, path)


func i(name: String, default: int, range_hint := "-1000000,1000000,1,or_greater,or_less", path := "") -> SKSchema:
	return add(name, TYPE_INT, default, PROPERTY_HINT_RANGE, range_hint, path)


func b(name: String, default: bool, path := "") -> SKSchema:
	return add(name, TYPE_BOOL, default, PROPERTY_HINT_NONE, "", path)


func s(name: String, default: String, path := "") -> SKSchema:
	return add(name, TYPE_STRING, default, PROPERTY_HINT_NONE, "", path)


func opt(name: String, options: PackedStringArray, default: String, path := "") -> SKSchema:
	return add(name, TYPE_STRING, default, PROPERTY_HINT_ENUM, ",".join(options), path)


func vec3(name: String, default := Vector3.ZERO, path := "") -> SKSchema:
	return add(name, TYPE_VECTOR3, default, PROPERTY_HINT_NONE, "", path)


func vec3i(name: String, default := Vector3i.ZERO, path := "") -> SKSchema:
	return add(name, TYPE_VECTOR3I, default, PROPERTY_HINT_NONE, "", path)


func color(name: String, default := Color.WHITE, path := "") -> SKSchema:
	return add(name, TYPE_COLOR, default, PROPERTY_HINT_COLOR_NO_ALPHA, "", path)


func node(name: String, types := "", path := "") -> SKSchema:
	return add(name, TYPE_NODE_PATH, NodePath(), PROPERTY_HINT_NODE_PATH_VALID_TYPES, types, path)


func resource(name: String, resource_type: String, path := "") -> SKSchema:
	return add(name, TYPE_OBJECT, null, PROPERTY_HINT_RESOURCE_TYPE, resource_type, path)


func merged(other: SKSchema) -> SKSchema:
	for entry in other.entries:
		add(entry.name, entry.type, entry.default, entry.hint, entry.hint_string, entry.path)
	return self


func property_list(values: Dictionary, store_defaults: bool) -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for entry in entries:
		var usage := PROPERTY_USAGE_EDITOR
		if store_defaults or values.has(entry.name):
			usage |= PROPERTY_USAGE_STORAGE
		out.append({"name": entry.name, "type": entry.type, "hint": entry.hint, "hint_string": entry.hint_string, "usage": usage})
	return out


func default_of(name: String) -> Variant:
	var entry = index.get(name)
	if entry == null:
		return null
	var value = entry.default
	if value is Object and value != null:
		return null
	return value


static func coerce(type: int, value: Variant) -> Variant:
	var actual := typeof(value)
	if actual == type:
		return value
	match type:
		TYPE_FLOAT:
			if actual == TYPE_INT or actual == TYPE_BOOL:
				return float(value)
		TYPE_INT:
			if actual == TYPE_FLOAT or actual == TYPE_BOOL:
				return int(value)
		TYPE_BOOL:
			if actual == TYPE_INT or actual == TYPE_FLOAT:
				return value != 0
		TYPE_VECTOR3:
			if actual == TYPE_ARRAY or actual == TYPE_PACKED_FLOAT32_ARRAY or actual == TYPE_PACKED_FLOAT64_ARRAY:
				if value.size() >= 3:
					return Vector3(value[0], value[1], value[2])
			elif actual == TYPE_VECTOR3I:
				return Vector3(value)
		TYPE_VECTOR3I:
			if actual == TYPE_ARRAY and value.size() >= 3:
				return Vector3i(int(value[0]), int(value[1]), int(value[2]))
			elif actual == TYPE_VECTOR3:
				return Vector3i(value)
		TYPE_COLOR:
			if (actual == TYPE_ARRAY or actual == TYPE_PACKED_FLOAT32_ARRAY or actual == TYPE_PACKED_FLOAT64_ARRAY) and value.size() >= 3:
				return Color(value[0], value[1], value[2], value[3] if value.size() > 3 else 1.0)
		TYPE_STRING:
			if actual == TYPE_STRING_NAME:
				return String(value)
		TYPE_NODE_PATH:
			if actual == TYPE_STRING or actual == TYPE_STRING_NAME:
				return NodePath(String(value))
	return value


func nested(values: Dictionary, resolve: Callable = Callable(), only_set := false) -> Dictionary:
	var out := {}
	for entry in entries:
		if only_set and not values.has(entry.name):
			continue
		var value = values[entry.name] if values.has(entry.name) else entry.default
		if value == null:
			continue
		if entry.type == TYPE_NODE_PATH:
			if resolve.is_valid():
				value = resolve.call(value)
			if value == null or String(value) == "":
				continue
		elif entry.type == TYPE_OBJECT:
			continue
		SKUtil.put_path(out, entry.path, SKUtil.json_value(value))
	return out
