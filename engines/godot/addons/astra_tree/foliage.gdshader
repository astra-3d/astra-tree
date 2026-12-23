shader_type spatial;
render_mode cull_disabled, alpha_to_coverage;

#include "wind.gdshaderinc"

uniform vec4 albedo : source_color = vec4(1.0);
uniform float roughness : hint_range(0.0, 1.0) = 0.65;
/** How much light comes through from behind. */
uniform float through : hint_range(0.0, 1.0) = 0.55;
/** Whether some of its cards face the viewer. Without them CUSTOM0 has only two numbers. */
uniform bool has_turns = false;
uniform sampler2D color_map : source_color, hint_default_white, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_map : hint_normal, filter_linear_mipmap_anisotropic;

void vertex() {
	vec3 p = VERTEX;
	if (has_turns) {
		vec3 eye = (inverse(MODEL_MATRIX) * vec4(CAMERA_POSITION_WORLD, 1.0)).xyz;
		p = faced(p, CUSTOM0.zw, eye);
	}
	VERTEX = blown(p, UV2, CUSTOM0.xy, MODEL_MATRIX, TIME);
}

void fragment() {
	vec4 picture = texture(color_map, UV);
	vec3 color = picture.rgb * COLOR.rgb * albedo.rgb;
	// Normals point out of the crown on both sides. Godot turns those at the back around.
	if (!FRONT_FACING) {
		NORMAL = -NORMAL;
	}
	ALBEDO = color;
	NORMAL_MAP = texture(normal_map, UV).xyz;
	NORMAL_MAP_DEPTH = 0.8;
	ROUGHNESS = roughness;
	SPECULAR = 0.2;
	// Green leaves glow yellowish, and petals in their own colour.
	float green = clamp((color.g - max(color.r, color.b)) / max(color.g, 0.001) * 4.0, 0.0, 1.0);
	BACKLIGHT = color * mix(vec3(1.0), vec3(1.15, 1.2, 0.5), green) * through;
	ALPHA = picture.a;
	ALPHA_SCISSOR_THRESHOLD = 0.4;
	ALPHA_ANTIALIASING_EDGE = 0.3;
	ALPHA_TEXTURE_COORDINATE = UV * vec2(textureSize(color_map, 0));
}
