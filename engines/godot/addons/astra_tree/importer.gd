@tool
extends EditorScenePostImportPlugin
## Adds settings for plants to the Import dock, and sets up those without a script.

const Setup = preload("setup.gd")


func _get_import_options(path: String) -> void:
	if path.is_empty() or path.get_extension() in ["glb", "gltf"]:
		add_import_option_advanced(TYPE_FLOAT, "astra_tree/wind", 0.4, PROPERTY_HINT_RANGE, "0,1,0.01")
		add_import_option_advanced(TYPE_FLOAT, "astra_tree/level_distance", 1.0, PROPERTY_HINT_RANGE, "0.1,10,0.1")


func _post_process(scene: Node) -> void:
	Setup.dress(scene, get_option_value("astra_tree/wind"), get_option_value("astra_tree/level_distance"))
