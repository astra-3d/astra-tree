shader_type spatial;

#include "wind.gdshaderinc"

uniform vec4 albedo : source_color = vec4(1.0);
uniform float roughness : hint_range(0.0, 1.0) = 0.95;
uniform sampler2D color_map : source_color, hint_default_white, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_map : hint_normal, filter_linear_mipmap_anisotropic;
/** Light that gets into cracks in red, roughness in green. */
uniform sampler2D surface_map : hint_default_white, filter_linear_mipmap_anisotropic;

void vertex() {
	VERTEX = blown(VERTEX, UV2, CUSTOM0.xy, MODEL_MATRIX, TIME);
}

void fragment() {
	vec2 surface = texture(surface_map, UV).rg;
	ALBEDO = texture(color_map, UV).rgb * COLOR.rgb * albedo.rgb;
	NORMAL_MAP = texture(normal_map, UV).xyz;
	ROUGHNESS = surface.g * roughness;
	SPECULAR = 0.3;
	AO = surface.r;
	AO_LIGHT_AFFECT = 0.3;
}
