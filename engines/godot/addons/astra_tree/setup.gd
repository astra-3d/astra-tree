@tool
extends RefCounted
## Gives a plant from Astra Tree its shaders and levels.

const BARK := preload("bark.gdshader")
const FOLIAGE := preload("foliage.gdshader")
## Up to how many times its own size away each level is shown. The last one has no end.
const REACH: Array[float] = [2.5, 6.0, 14.0]


## Does nothing to scenes that are no plants.
static func dress(scene: Node, wind := 0.4, level_distance := 1.0) -> void:
	var plants: Array[MeshInstance3D] = []
	for node: MeshInstance3D in scene.find_children("*", "MeshInstance3D", true, false):
		var extras: Variant = node.get_meta("extras", {})
		if extras is Dictionary and extras.has("astra_tree"):
			plants.append(node)
	var made := {}
	var size := 0.0
	for plant in plants:
		size = maxf(size, plant.get_aabb().get_longest_axis_size())
		# Plants have their own levels, so Godot need not simplify thin sheets.
		plant.lod_bias = 128.0
		for i in plant.mesh.get_surface_count():
			var old := plant.mesh.surface_get_material(i)
			if old is ShaderMaterial:
				old.set_shader_parameter("wind_strength", wind)
				continue
			if not old is BaseMaterial3D:
				continue
			if not made.has(old):
				made[old] = _material(old, wind)
			var format: int = plant.mesh.surface_get_format(i) >> Mesh.ARRAY_FORMAT_CUSTOM0_SHIFT
			if format & Mesh.ARRAY_FORMAT_CUSTOM_MASK == Mesh.ARRAY_CUSTOM_RGBA_FLOAT:
				made[old].set_shader_parameter("has_turns", true)
			plant.mesh.surface_set_material(i, made[old])
	if plants.size() < 2:
		return
	for i in plants.size():
		if i > 0:
			plants[i].visibility_range_begin = REACH[mini(i, REACH.size()) - 1] * size * level_distance
		if i + 1 < plants.size():
			plants[i].visibility_range_end = REACH[mini(i, REACH.size() - 1)] * size * level_distance


static func _material(old: BaseMaterial3D, wind: float) -> ShaderMaterial:
	var out := ShaderMaterial.new()
	var thin := old.cull_mode == BaseMaterial3D.CULL_DISABLED
	out.resource_name = old.resource_name
	out.shader = FOLIAGE if thin else BARK
	out.set_shader_parameter("wind_strength", wind)
	out.set_shader_parameter("albedo", old.albedo_color)
	out.set_shader_parameter("roughness", old.roughness)
	if old.albedo_texture:
		out.set_shader_parameter("color_map", old.albedo_texture)
	if old.normal_texture:
		out.set_shader_parameter("normal_map", old.normal_texture)
	if not thin and old.roughness_texture:
		out.set_shader_parameter("surface_map", old.roughness_texture)
	return out
