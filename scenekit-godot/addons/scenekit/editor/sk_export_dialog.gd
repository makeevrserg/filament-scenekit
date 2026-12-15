@tool
class_name SKExportDialog
extends AcceptDialog

signal export_finished(report: Dictionary)

enum _Phase { IDLE, BUILD, IMAGES, FILES, TOOLS, DONE }

const STEP_EASE_SECONDS := 8.0
const MAX_CHUNKS_PER_FRAME := 32

var _scene: Node3D
var _ui_scale := 1.0
var _run_matgen := true
var _phase: int = _Phase.IDLE
var _running := false
var _cancelled := false

var _plan: Dictionary = {}
var _exporter: SKExporter
var _built: Dictionary = {}
var _report: Dictionary = {"ok": true, "matgen": {}, "matgen_mobile": {}, "pack": {}}
var _warnings := PackedStringArray()
var _audit: Dictionary = {}

var _image_index := 0
var _image_count := 0
var _steps: Array[Dictionary] = []
var _tool_index := 0
var _active_pid := -1
var _active_stdio: FileAccess
var _active_stderr: FileAccess
var _active_stdio_bytes := PackedByteArray()
var _active_stderr_bytes := PackedByteArray()
var _step_started_msec := 0
var _export_started_msec := 0
var _current_step_label := ""
var _current_step_num := 1
var _total_steps := 5

var _step_label: Label
var _progress_bar: ProgressBar
var _detail_label: Label
var _error_box: TextEdit


static func open(
	parent: Node,
	scene: Node3D,
	out_dir := "",
	run_matgen := true,
	ui_scale := 1.0,
	on_finished := Callable(),
) -> SKExportDialog:
	var dialog := SKExportDialog.new(ui_scale)
	if on_finished.is_valid():
		dialog.export_finished.connect(on_finished)
	parent.add_child(dialog)
	dialog.start(scene, out_dir, run_matgen)
	return dialog


func _init(ui_scale := 1.0) -> void:
	_ui_scale = maxf(ui_scale, 1.0)
	title = "Exporting SceneKit Scene"
	exclusive = true
	transient = true
	dialog_hide_on_ok = false
	ok_button_text = "Cancel"
	_build_ui(_ui_scale)
	confirmed.connect(_on_cancel_or_close)
	canceled.connect(_on_cancel_or_close)
	close_requested.connect(_on_cancel_or_close)


func _exit_tree() -> void:
	if _running:
		_cancel_export(false)
	else:
		_terminate_active_process()


func start(scene: Node3D, out_dir := "", run_matgen := true) -> void:
	_scene = scene
	_run_matgen = run_matgen
	_cancelled = false
	_running = true
	_export_started_msec = Time.get_ticks_msec()
	_exporter = null
	_report = {"ok": true, "matgen": {}, "matgen_mobile": {}, "pack": {}}
	_warnings = PackedStringArray()
	_audit = {}
	_error_box.visible = false
	ok_button_text = "Cancel"
	title = "Exporting %s" % String(scene.name)

	_plan = SKExporter.resolve_export_plan(scene, out_dir, run_matgen)
	if not bool(_plan.ok):
		var err_warnings: PackedStringArray = _plan.get("warnings", PackedStringArray())
		_warnings = err_warnings
		_detail_label.text = String(_plan.get("dir", ""))
		_detail_label.tooltip_text = _detail_label.text
		_finish_failed("Invalid export configuration", -1, "\n".join(err_warnings))
		return

	_total_steps = 5 if run_matgen else 2
	_detail_label.text = "Output: %s" % String(_plan.dir)
	_detail_label.tooltip_text = String(_plan.dir)
	_set_progress(1, "Building scene graph...", 2.0)
	_phase = _Phase.BUILD
	set_process(true)
	popup_centered(_compact_size())


func _process(_delta: float) -> void:
	if not _running or _cancelled:
		set_process(false)
		return
	match _phase:
		_Phase.BUILD:
			_tick_build()
		_Phase.IMAGES:
			_tick_images()
		_Phase.FILES:
			_tick_files()
		_Phase.TOOLS:
			_tick_tools()
		_:
			set_process(false)


func _tick_build() -> void:
	if not is_instance_valid(_scene):
		_finish_failed("Scene was freed before export completed", -1, "")
		return
	_exporter = SKExporter.new()
	_built = _exporter.build(_scene)
	_warnings = _exporter.warnings
	_audit = _built.get("audit", {})
	var manifest: Dictionary = _built.manifest
	var images: Array = manifest.get("images", [])
	_image_count = images.size()
	_image_index = 0
	DirAccess.make_dir_recursive_absolute(String(_plan.work_dir))
	if _image_count > 0:
		_set_progress(2, "Writing textures (0/%d)..." % _image_count, 8.0)
		_phase = _Phase.IMAGES
	else:
		_set_progress(2, "Writing meshes and manifest...", 20.0)
		_phase = _Phase.FILES


func _tick_images() -> void:
	if _image_index < _image_count:
		_exporter.write_image(_built, String(_plan.work_dir), _image_index)
		_image_index += 1
		var frac := float(_image_index) / float(_image_count)
		_set_progress(2, "Writing textures (%d/%d)..." % [_image_index, _image_count], 8.0 + 14.0 * frac)
		return
	_set_progress(2, "Writing meshes and manifest...", 22.0)
	_phase = _Phase.FILES


func _tick_files() -> void:
	var work_dir := String(_plan.work_dir)
	if not _exporter.write_manifest_and_files(_built, work_dir):
		_finish_failed("Failed to write scene manifest or mesh files", -1, work_dir)
		return
	if not _run_matgen:
		_finish_success()
		return
	_steps = SKExporter.tool_steps(work_dir, String(_plan.bundle_path))
	_tool_index = 0
	_phase = _Phase.TOOLS
	_start_next_tool()


func _start_next_tool() -> void:
	if _tool_index >= _steps.size():
		_finish_success()
		return
	var step: Dictionary = _steps[_tool_index]
	var tool_name := String(step.tool)
	var resolved := SKExporter.resolve_tool(tool_name)
	if not bool(resolved.ok):
		var err_msg := String(resolved.error)
		_report[String(step.key)] = {"code": -1, "output": err_msg}
		_finish_failed(String(step.label), -1, err_msg)
		return
	var args: PackedStringArray = step.args
	var info: Dictionary = OS.execute_with_pipe(String(resolved.path), args, false)
	var pid := int(info.get("pid", -1))
	if pid <= 0:
		var start_err := "Failed to spawn %s" % String(resolved.path)
		_report[String(step.key)] = {"code": -1, "output": start_err}
		_finish_failed(String(step.label), -1, start_err)
		return
	_active_pid = pid
	_active_stdio = info.get("stdio")
	_active_stderr = info.get("stderr")
	_active_stdio_bytes.clear()
	_active_stderr_bytes.clear()
	_step_started_msec = Time.get_ticks_msec()
	_current_step_num = 3 + _tool_index
	_current_step_label = String(step.label)
	var stage_start := 25.0 + float(_tool_index) * (73.0 / float(_steps.size()))
	_set_progress(_current_step_num, _current_step_label, stage_start)


func _tick_tools() -> void:
	if _active_pid <= 0:
		return
	_drain_pipes(false)
	var elapsed := float(Time.get_ticks_msec() - _step_started_msec) / 1000.0
	var span := 73.0 / float(maxi(_steps.size(), 1))
	var stage_start := 25.0 + float(_tool_index) * span
	var eased := stage_start + (span - 2.0) * (1.0 - exp(-elapsed / STEP_EASE_SECONDS))
	_set_progress(_current_step_num, "%s (%.1fs)" % [_current_step_label, elapsed], eased)

	if OS.is_process_running(_active_pid):
		return

	_drain_pipes(true)
	var code := OS.get_process_exit_code(_active_pid)
	_close_pipes()
	_active_pid = -1

	var step: Dictionary = _steps[_tool_index]
	var key := String(step.key)
	var output := _decode_output()
	_report[key] = {"code": code, "output": output}
	if code != 0:
		_finish_failed(String(step.label), code, output)
		return
	_tool_index += 1
	_start_next_tool()


func _drain_pipes(until_empty: bool) -> void:
	_active_stdio_bytes = _drain_single_pipe(_active_stdio, _active_stdio_bytes, until_empty)
	_active_stderr_bytes = _drain_single_pipe(_active_stderr, _active_stderr_bytes, until_empty)


static func _drain_single_pipe(pipe: FileAccess, dest: PackedByteArray, until_empty: bool) -> PackedByteArray:
	if pipe == null:
		return dest
	var chunks := 0
	while until_empty or chunks < MAX_CHUNKS_PER_FRAME:
		var chunk := pipe.get_buffer(4096)
		if chunk.is_empty():
			break
		dest.append_array(chunk)
		chunks += 1
	return dest


func _decode_output() -> String:
	var parts := PackedStringArray()
	var stdout_text := _active_stdio_bytes.get_string_from_utf8().strip_edges()
	var stderr_text := _active_stderr_bytes.get_string_from_utf8().strip_edges()
	if stdout_text != "":
		parts.append(stdout_text)
	if stderr_text != "":
		parts.append(stderr_text)
	return "\n".join(parts)


func _close_pipes() -> void:
	if _active_stdio != null:
		_active_stdio.close()
		_active_stdio = null
	if _active_stderr != null:
		_active_stderr.close()
		_active_stderr = null


func _terminate_active_process() -> void:
	if _active_pid > 0:
		OS.kill(_active_pid)
		_active_pid = -1
	_close_pipes()


func _finalize_report(ok: bool, cancelled: bool) -> void:
	_running = false
	_phase = _Phase.DONE
	set_process(false)
	_terminate_active_process()
	if bool(_plan.get("is_bundle_target", false)):
		SKExporter.cleanup_dir(String(_plan.work_dir))
	_report["ok"] = ok
	_report["cancelled"] = cancelled
	_report["dir"] = String(_plan.get("dir", ""))
	_report["bundle"] = String(_plan.get("bundle_path", "")) if ok and _run_matgen else ""
	_report["warnings"] = _exporter.warnings if _exporter != null else _warnings
	_report["audit"] = _audit
	_report["elapsed_sec"] = float(Time.get_ticks_msec() - _export_started_msec) / 1000.0


func _finish_success() -> void:
	_progress_bar.value = 100.0
	_finalize_report(true, false)
	export_finished.emit(_report)
	hide()
	queue_free()


func _finish_failed(step_label: String, code: int, details: String) -> void:
	_finalize_report(false, false)
	title = "Export Failed"
	_step_label.text = "%s failed (exit %d)" % [step_label, code] if code >= 0 else step_label
	if details != "":
		_error_box.text = details
		_error_box.visible = true
	ok_button_text = "Close"
	popup_centered(_error_size() if details != "" else _compact_size())
	export_finished.emit(_report)


func _cancel_export(close_window: bool) -> void:
	_cancelled = true
	_finalize_report(false, true)
	export_finished.emit(_report)
	if close_window:
		hide()
		queue_free()


func _on_cancel_or_close() -> void:
	if not _running:
		hide()
		queue_free()
		return
	_cancel_export(true)


func _set_progress(step_num: int, label_text: String, percent: float) -> void:
	_step_label.text = "Step %d/%d  ·  %s" % [step_num, _total_steps, label_text]
	_progress_bar.value = clampf(percent, 0.0, 100.0)


func _compact_size() -> Vector2i:
	return Vector2i(int(round(460.0 * _ui_scale)), int(round(150.0 * _ui_scale)))


func _error_size() -> Vector2i:
	return Vector2i(int(round(520.0 * _ui_scale)), int(round(340.0 * _ui_scale)))


func _build_ui(scale: float) -> void:
	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", int(round(8.0 * scale)))
	add_child(root)

	_step_label = Label.new()
	_step_label.text = "Preparing export..."
	_step_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	root.add_child(_step_label)

	_progress_bar = ProgressBar.new()
	_progress_bar.min_value = 0.0
	_progress_bar.max_value = 100.0
	_progress_bar.value = 0.0
	_progress_bar.show_percentage = true
	root.add_child(_progress_bar)

	_detail_label = Label.new()
	_detail_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_detail_label.modulate = Color(1.0, 1.0, 1.0, 0.72)
	root.add_child(_detail_label)

	_error_box = TextEdit.new()
	_error_box.editable = false
	_error_box.wrap_mode = TextEdit.LINE_WRAPPING_BOUNDARY
	_error_box.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_error_box.visible = false
	root.add_child(_error_box)
