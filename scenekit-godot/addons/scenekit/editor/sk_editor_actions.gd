@tool
extends RefCounted


func export_current() -> void:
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


func _find_scene(root: Node) -> SKScene:
	if root == null:
		return null
	for node in root.get_tree().get_nodes_in_group("sk_scenes"):
		if node == root or root.is_ancestor_of(node):
			return node as SKScene
	return null
