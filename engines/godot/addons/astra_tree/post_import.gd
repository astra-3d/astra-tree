@tool
extends EditorScenePostImport
## What the import settings of an exported plant name, so that it works without the plugin.

const Setup = preload("setup.gd")


func _post_import(scene: Node) -> Object:
	Setup.dress(scene)
	return scene
