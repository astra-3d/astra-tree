// The wind of docs/wind.md. UV2 is sway and swing, CUSTOM0 flutter, phase and the card's turn.
group_uniforms wind;
uniform float wind_strength : hint_range(0.0, 1.0) = 0.4;
/** Where it blows to, seen from above. */
uniform vec2 wind_direction = vec2(1.0, 0.3);
group_uniforms;

vec3 blown(vec3 p, vec2 far, vec2 near, mat4 model, float time) {
	// Plants do not move in step.
	float t = time + fract(sin(dot(model[3].xz, vec2(12.9898, 78.233))) * 43758.5453) * 60.0;
	vec3 world = vec3(wind_direction.x, 0.0, wind_direction.y);
	// The plant may be turned and scaled, the wind is not.
	vec3 to = normalize(transpose(mat3(model)) * world + vec3(1e-5, 0.0, 0.0));
	vec3 side = vec3(-to.z, 0.0, to.x);
	float gust = 0.6 + 0.25 * sin(t * 0.7) + 0.15 * sin(t * 1.9 + 1.0);
	float turn = near.y * TAU;
	vec3 whole = to * gust + side * 0.12 * sin(t * 1.1);
	vec3 branch = to * (0.35 + 0.5 * sin(t * 1.7 + turn))
			+ side * 0.4 * sin(t * 1.3 + turn * 2.0)
			+ vec3(0.0, 0.35 * sin(t * 2.3 + turn * 3.0), 0.0);
	vec3 leaf = vec3(
			sin(t * 7.1 + p.x * 9.0 + p.y * 5.0),
			sin(t * 8.3 + p.y * 7.0 + p.z * 11.0),
			sin(t * 6.7 + p.z * 8.0 + p.x * 6.0));
	return p + (whole * far.x + branch * far.y * gust + leaf * near.x * gust) * wind_strength;
}

// Turns a card that faces the viewer.
vec3 faced(vec3 p, vec2 turn, vec3 eye) {
	if (turn == vec2(0.0)) {
		return p;
	}
	vec3 middle = p - vec3(turn, 0.0);
	vec3 to = eye - middle;
	vec3 right = normalize(cross(vec3(0.0, 1.0, 0.0), to) + vec3(1e-5, 0.0, 0.0));
	vec3 up = normalize(cross(to, right));
	return middle + right * turn.x + up * turn.y;
}
