@tool
extends EditorPlugin

const Inspector := preload("res://addons/scenekit/editor/sk_inspector.gd")

var _inspector: EditorInspectorPlugin


func _enter_tree() -> void:
	_inspector = Inspector.new()
	add_inspector_plugin(_inspector)
	add_tool_menu_item("SceneKit: Export", _export_current)
	get_undo_redo().history_changed.connect(_mark_scenes_dirty)
	get_undo_redo().version_changed.connect(_mark_scenes_dirty)


func _exit_tree() -> void:
	if get_undo_redo().history_changed.is_connected(_mark_scenes_dirty):
		get_undo_redo().history_changed.disconnect(_mark_scenes_dirty)
	if get_undo_redo().version_changed.is_connected(_mark_scenes_dirty):
		get_undo_redo().version_changed.disconnect(_mark_scenes_dirty)
	remove_tool_menu_item("SceneKit: Export")
	if _inspector != null:
		remove_inspector_plugin(_inspector)
		_inspector = null


func _mark_scenes_dirty() -> void:
	for scene in get_tree().get_nodes_in_group("sk_scenes"):
		scene.mark_dirty()


func _export_current() -> void:
	var root := EditorInterface.get_edited_scene_root()
	var scene := _find_scene(root)
	if scene == null:
		push_error("SceneKit: the open scene has no SKScene node")
		return
	var report := SKExporter.export_scene(scene)
	for warning in report.warnings:
		push_warning("SceneKit: " + warning)
	print("SceneKit: exported to %s (%s), matgen exit %s" % [report.dir, "ok" if report.ok else "FAILED", report.matgen.get("code", "skipped")])
	if report.matgen.get("code", 0) != 0:
		push_error("SceneKit matgen: " + String(report.matgen.get("output", "")))


func _find_scene(node: Node) -> SKScene:
	if node == null:
		return null
	if node is SKScene:
		return node as SKScene
	for child in node.get_children():
		var found := _find_scene(child)
		if found != null:
			return found
	return null
