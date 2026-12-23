@tool
extends EditorPlugin
## Sets plants up when Godot imports them.

const Importer = preload("importer.gd")
var importer: EditorScenePostImportPlugin


func _enter_tree() -> void:
	importer = Importer.new()
	add_scene_post_import_plugin(importer)


func _exit_tree() -> void:
	remove_scene_post_import_plugin(importer)
	importer = null
