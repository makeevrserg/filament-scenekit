extends SceneTree

const USAGE := "usage: godot --headless --path <project> --script res://addons/scenekit/export_cli.gd -- <scene.tscn> [out_dir] [--no-matgen]"


func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var positional: Array[String] = []
	var run_matgen := true
	for arg in args:
		if arg == "--no-matgen":
			run_matgen = false
		else:
			positional.append(arg)
	if positional.is_empty():
		push_error(USAGE)
		quit(2)
		return
	var packed := load(positional[0]) as PackedScene
	if packed == null:
		push_error("cannot load " + positional[0])
		quit(2)
		return
	var root := packed.instantiate()
	get_root().add_child(root)
	var scene := _find_scene(root)
	if scene == null:
		push_error("no SKScene in " + positional[0])
		quit(2)
		return
	var out := positional[1] if positional.size() > 1 else ""
	var report := SKExporter.export_scene(scene, out, run_matgen)
	var audit: Dictionary = report.get("audit", {})
	if not audit.is_empty():
		print("mobile budget: ", SKPerfAudit.format_summary(audit.get("summary", {})))
	for warning in report.warnings:
		print("warning: ", warning)
	print("exported to ", report.dir, ": ", "ok" if report.ok else "FAILED")
	if String(report.get("bundle", "")) != "":
		print("bundle: ", report.bundle)
	if report.matgen.size() > 0:
		print("matgen exit ", report.matgen.get("code"), " ", report.matgen.get("output", ""))
	if report.get("matgen_mobile", {}).size() > 0:
		print("matgen mobile exit ", report.matgen_mobile.get("code"), " ", report.matgen_mobile.get("output", ""))
	if report.pack.size() > 0:
		print("pack exit ", report.pack.get("code"), " ", report.pack.get("output", ""))
	quit(0 if report.ok else 1)


func _find_scene(node: Node) -> SKScene:
	if node is SKScene:
		return node as SKScene
	for child in node.get_children():
		var found := _find_scene(child)
		if found != null:
			return found
	return null
