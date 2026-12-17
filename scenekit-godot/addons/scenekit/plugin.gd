@tool
extends EditorPlugin

const INSPECTOR_PATH := "res://addons/scenekit/editor/sk_inspector.gd"
const ACTIONS_PATH := "res://addons/scenekit/editor/sk_editor_actions.gd"
const ISSUES_URL := "https://github.com/makeevrserg/filament-scenekit/issues"

var _inspector: EditorInspectorPlugin
var _actions
var _registered := false


func _enter_tree() -> void:
	if not ClassDB.class_exists("SKCore"):
		_report_missing_extension()
		return
	_inspector = load(INSPECTOR_PATH).new()
	add_inspector_plugin(_inspector)
	_actions = load(ACTIONS_PATH).new()
	add_tool_menu_item("SceneKit: Export", _actions.export_current)
	get_undo_redo().history_changed.connect(_mark_scenes_dirty)
	get_undo_redo().version_changed.connect(_mark_scenes_dirty)
	_registered = true


func _exit_tree() -> void:
	if not _registered:
		return
	_registered = false
	if get_undo_redo().history_changed.is_connected(_mark_scenes_dirty):
		get_undo_redo().history_changed.disconnect(_mark_scenes_dirty)
	if get_undo_redo().version_changed.is_connected(_mark_scenes_dirty):
		get_undo_redo().version_changed.disconnect(_mark_scenes_dirty)
	remove_tool_menu_item("SceneKit: Export")
	_actions = null
	if _inspector != null:
		remove_inspector_plugin(_inspector)
		_inspector = null


func _report_missing_extension() -> void:
	var message := "SceneKit: the native extension did not load for %s/%s. The SceneKit addon cannot work without it. Please open an issue at %s with your Godot version (%s), OS/architecture and the editor Output log." % [OS.get_name(), Engine.get_architecture_name(), ISSUES_URL, Engine.get_version_info().string]
	push_error(message)
	var dialog := AcceptDialog.new()
	dialog.title = "SceneKit"
	dialog.dialog_text = message
	dialog.confirmed.connect(dialog.queue_free)
	dialog.canceled.connect(dialog.queue_free)
	EditorInterface.popup_dialog_centered(dialog)


func _mark_scenes_dirty() -> void:
	for scene in get_tree().get_nodes_in_group("sk_scenes"):
		scene.mark_dirty()
