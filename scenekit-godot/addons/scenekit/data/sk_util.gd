@tool
class_name SKUtil
extends RefCounted

const ROTATION_ORDERS: PackedStringArray = ["xyz", "xzy", "yxz", "yzx", "zxy", "zyx"]


static func new_uuid() -> String:
	var bytes := Crypto.new().generate_random_bytes(16)
	bytes[6] = (bytes[6] & 0x0f) | 0x40
	bytes[8] = (bytes[8] & 0x3f) | 0x80
	var hex := bytes.hex_encode()
	return "%s-%s-%s-%s-%s" % [hex.substr(0, 8), hex.substr(8, 4), hex.substr(12, 4), hex.substr(16, 4), hex.substr(20, 12)]


static func uuid_from(text: String) -> String:
	var hex := text.md5_text()
	return "%s-%s-4%s-8%s-%s" % [hex.substr(0, 8), hex.substr(8, 4), hex.substr(13, 3), hex.substr(17, 3), hex.substr(20, 12)]


static func id_safe(text: String) -> String:
	var out := ""
	for i in text.length():
		var c := text[i]
		var code := c.unicode_at(0)
		var keep := (code >= 48 and code <= 57) or (code >= 65 and code <= 90) or (code >= 97 and code <= 122) or c == "_" or c == "-"
		out += c if keep else "_"
	return out


static func rotation_order(node: Node3D) -> String:
	return ROTATION_ORDERS[clampi(int(node.rotation_order), 0, 5)]


static func rgb(c: Color) -> Array:
	return [c.r, c.g, c.b]


static func rgba(c: Color) -> Array:
	return [c.r, c.g, c.b, c.a]


static func vec3(v: Vector3) -> Array:
	return [v.x, v.y, v.z]


static func json_value(value: Variant) -> Variant:
	match typeof(value):
		TYPE_VECTOR2, TYPE_VECTOR2I:
			return [value.x, value.y]
		TYPE_VECTOR3, TYPE_VECTOR3I:
			return [value.x, value.y, value.z]
		TYPE_COLOR:
			return [value.r, value.g, value.b]
		TYPE_PACKED_STRING_ARRAY, TYPE_PACKED_FLOAT32_ARRAY, TYPE_PACKED_FLOAT64_ARRAY, TYPE_PACKED_INT32_ARRAY:
			return Array(value)
		TYPE_STRING_NAME:
			return String(value)
		TYPE_NODE_PATH:
			return String(value)
		_:
			return value


static func put_path(root: Dictionary, path: String, value: Variant) -> void:
	var parts := path.split("/")
	var at := root
	for i in parts.size() - 1:
		var key := parts[i]
		if not at.has(key) or typeof(at[key]) != TYPE_DICTIONARY:
			at[key] = {}
		at = at[key]
	at[parts[parts.size() - 1]] = value


static func typed_value(value: Variant) -> Dictionary:
	match typeof(value):
		TYPE_BOOL:
			return {"kind": "bool", "value": value}
		TYPE_INT, TYPE_FLOAT:
			return {"kind": "number", "value": value}
		TYPE_STRING, TYPE_STRING_NAME:
			return {"kind": "enum", "value": String(value)}
		_:
			return {"kind": "number", "value": 0}


static func snake_path(path: String) -> String:
	var out := ""
	for i in path.length():
		var c := path[i]
		if c != c.to_lower():
			out += "_" + c.to_lower()
		else:
			out += c
	return out
