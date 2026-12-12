@tool
class_name SKTypedValue
extends RefCounted


static func manifest(kind: String, number: float, flag: bool, text: String) -> Dictionary:
	match kind:
		"bool":
			return {"kind": "bool", "value": flag}
		"enum":
			return {"kind": "enum", "value": text}
		_:
			return {"kind": "number", "value": number}


static func legacy_kind(value: Variant) -> String:
	match typeof(value):
		TYPE_BOOL:
			return "bool"
		TYPE_INT, TYPE_FLOAT:
			return "number"
		_:
			return "enum"
