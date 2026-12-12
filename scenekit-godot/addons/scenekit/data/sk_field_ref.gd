@tool
class_name SKFieldRef
extends Resource

@export var node: NodePath
@export var enabled := true
@export_range(0.0, 1.0, 0.001, "or_greater") var opacity := 1.0
@export_enum("normal", "add", "subtract", "multiply", "max", "min") var blend := "normal"
@export var value := true
@export var color := true
@export var direction := true
