struct Scene {
    view: mat4x4<f32>,
    /// From the picture back into the world.
    back: mat4x4<f32>,
    light: mat4x4<f32>,
    eye: vec4<f32>,
    /// Towards the sun, and whether there are shadows.
    sun: vec4<f32>,
    /// Where the wind blows to, and how strong it is.
    wind: vec4<f32>,
    /// Seconds, the selected generator or -1, the size of the plant, whether there is a ground.
    now: vec4<f32>,
}
@group(0) @binding(0) var<uniform> scene: Scene;
@group(1) @binding(0) var pictures: texture_2d<f32>;
@group(1) @binding(1) var bumps: texture_2d<f32>;
@group(1) @binding(2) var smooth_sampler: sampler;
/// How much brighter it is than its picture, whether there is one, and how deep its relief is
/// compared to its width.
@group(1) @binding(3) var<uniform> look: vec4<f32>;
/// The light that gets to a place, how rough it is, nothing, and its height.
@group(1) @binding(4) var surfaces: texture_2d<f32>;
/// A scan of the same bark for what is too small for the picture, and how often it repeats over
/// that. No repeats if there is none.
@group(1) @binding(5) var grains: texture_2d<f32>;
@group(1) @binding(6) var grain_bumps: texture_2d<f32>;
@group(1) @binding(7) var<uniform> grain_size: vec4<f32>;
@group(2) @binding(0) var shadow_map: texture_depth_2d;
@group(2) @binding(1) var shadow_sampler: sampler_comparison;

struct In {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    /// With the plant, with the branch, by itself, and when.
    @location(4) wind: vec4<f32>,
    /// Right and up from the middle of a card that faces the viewer.
    @location(5) turn: vec2<f32>,
    @builtin(instance_index) generator: u32,
}
struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) @interpolate(flat) chosen: f32,
    /// How much of a collar has ended.
    @location(5) ended: f32,
}

/// The way the wind moves a corner. `docs/wind.md` describes it for other engines.
fn blown(p: vec3<f32>, w: vec4<f32>) -> vec3<f32> {
    let t = scene.now.x;
    let to = scene.wind.xyz;
    let side = vec3(-to.z, 0., to.x);
    let gust = 0.6 + 0.25 * sin(t * 0.7) + 0.15 * sin(t * 1.9 + 1.);
    let turn = w.w * 6.2832;
    let whole = to * gust + side * 0.12 * sin(t * 1.1);
    let branch = to * (0.35 + 0.5 * sin(t * 1.7 + turn))
        + side * 0.4 * sin(t * 1.3 + turn * 2.)
        + vec3(0., 0.35 * sin(t * 2.3 + turn * 3.), 0.);
    let leaf = vec3(
        sin(t * 7.1 + p.x * 9. + p.y * 5.),
        sin(t * 8.3 + p.y * 7. + p.z * 11.),
        sin(t * 6.7 + p.z * 8. + p.x * 6.),
    );
    return p + (whole * w.x + branch * w.y * gust + leaf * max(w.z, 0.) * gust) * scene.wind.w;
}

/// Turns a card around its middle towards something. `docs/wind.md` describes it as well.
fn faced(p: vec3<f32>, turn: vec2<f32>, to: vec3<f32>) -> vec3<f32> {
    if all(turn == vec2(0.)) {
        return p;
    }
    let right = normalize(cross(vec3(0., 1., 0.), to) + vec3(1e-5, 0., 0.));
    let up = normalize(cross(to, right));
    return p - vec3(turn, 0.) + right * turn.x + up * turn.y;
}

@vertex
fn plant(v: In) -> Out {
    var o: Out;
    let to_eye = scene.eye.xyz - (v.position - vec3(v.turn, 0.));
    o.position = blown(faced(v.position, v.turn, to_eye), v.wind);
    o.clip = scene.view * vec4(o.position, 1.);
    o.normal = v.normal;
    o.uv = v.uv;
    o.color = v.color;
    o.ended = max(-v.wind.z, 0.);
    o.chosen = select(0., 1., f32(v.generator) == scene.now.y);
    return o;
}

fn linear(c: vec3<f32>) -> vec3<f32> {
    return pow(c, vec3(2.2));
}
/// Rolls off bright light, and writes it for the screen.
fn shown(c: vec3<f32>) -> vec4<f32> {
    let m = c * (1. + c * 0.12) / (1. + c * 0.55);
    return vec4(pow(max(m, vec3(0.)), vec3(1. / 2.2)), 1.);
}
fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.547);
}
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3. - 2. * f);
    return mix(
        mix(hash(i), hash(i + vec2(1., 0.)), u.x),
        mix(hash(i + vec2(0., 1.)), hash(i + vec2(1., 1.)), u.x),
        u.y,
    );
}

/// How much of the sun gets here.
fn sunlit(p: vec3<f32>, n: vec3<f32>) -> f32 {
    if scene.sun.w == 0. {
        return 1.;
    }
    let size = 2048.;
    // Away from the surface, or it would shade itself.
    let at = scene.light * vec4(p + n * scene.now.z * 0.0022, 1.);
    let uv = at.xy * vec2(0.5, -0.5) + 0.5;
    // Ground behind the plant is further than the map reaches, but its shadow is in it.
    let depth = min(at.z - 0.0012, 0.9999);
    var sum = 0.;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let off = vec2(f32(x), f32(y)) * 1.25 / size;
            sum += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + off, depth);
        }
    }
    let outside = any(uv < vec2(0.)) || any(uv > vec2(1.));
    return select(sum / 9., 1., outside);
}

const SUN = vec3<f32>(3.1, 2.75, 2.25);
const SKY = vec3<f32>(0.72, 0.79, 0.92);
const EARTH = vec3<f32>(0.26, 0.22, 0.17);

fn around(n: vec3<f32>, open: f32) -> vec3<f32> {
    return mix(EARTH, SKY, n.y * 0.5 + 0.5) * open;
}
fn marked(c: vec3<f32>, chosen: f32) -> vec3<f32> {
    return mix(c, c * 0.55 + vec3(0.95, 0.42, 0.06) * 0.55, chosen * 0.6);
}

/// The normal with the relief of a picture.
fn embossed(v: Out, bump: vec3<f32>, much: f32) -> vec3<f32> {
    // The way the picture lies on the surface.
    let dx = dpdx(v.position);
    let dy = dpdy(v.position);
    let du = dpdx(v.uv);
    let dv = dpdy(v.uv);
    let across = normalize(dx * dv.y - dy * du.y + vec3(1e-7));
    let turn = sign(du.x * dv.y - du.y * dv.x);
    // At a right angle, as engines have it.
    let along = cross(normalize(v.normal), across);
    return normalize(v.normal) * max(bump.z, 0.2)
        + (across * turn * bump.x + along * turn * bump.y) * much;
}
/// What a scan has that is finer than the picture of a trunk.
struct Grain {
    color: vec3<f32>,
    bump: vec2<f32>,
}
fn grain_at(uv: vec2<f32>, du: vec2<f32>, dv: vec2<f32>) -> Grain {
    if grain_size.x <= 0. {
        return Grain(vec3(1.), vec2(0.));
    }
    // The picture has all that is larger than some of its own pixels.
    let size = grain_size.xy;
    let pixels = vec2<f32>(textureDimensions(grains));
    let picture = vec2<f32>(textureDimensions(pictures));
    let known = log2(max(2.5 * pixels.x * size.x / picture.x, 1.));
    let at = uv * size;
    let step = max(length(du * size * pixels), length(dv * size * pixels));
    let level = max(log2(max(step, 1e-6)), 0.);
    if level >= known {
        return Grain(vec3(1.), vec2(0.));
    }
    let fine = textureSampleLevel(grains, smooth_sampler, at, level).rgb;
    let rough = textureSampleLevel(grains, smooth_sampler, at, known).rgb;
    let fine_bump = textureSampleLevel(grain_bumps, smooth_sampler, at, level).xy;
    let rough_bump = textureSampleLevel(grain_bumps, smooth_sampler, at, known).xy;
    let color = pow((fine + 0.02) / (rough + 0.02), vec3(2.2));
    return Grain(clamp(color, vec3(0.35), vec3(2.2)), (fine_bump - rough_bump) * 2.);
}
/// Where bark is seen that stands out, and how much of the sun its surroundings let through.
struct Relief {
    uv: vec2<f32>,
    sun: f32,
}
/// Follows the view into the relief of a picture until it meets the bark, and goes back from there
/// towards the sun. Flakes hide what is behind them, without a triangle more.
fn relief(v: Out) -> Relief {
    let flat_uv = vec2(v.uv.x, 1. - v.uv.y);
    let dx = dpdx(v.position);
    let dy = dpdy(v.position);
    let du = dpdx(flat_uv);
    let dv = dpdy(flat_uv);
    let area = du.x * dv.y - du.y * dv.x;
    if look.z <= 0. || abs(area) < 1e-14 {
        return Relief(flat_uv, 1.);
    }
    let n = normalize(v.normal);
    // Metres on the bark for the width and the height of the picture.
    let across = (dx * dv.y - dy * du.y) / area;
    let along = (dy * du.x - dx * dv.x) / area;
    // The foot of a trunk is far wider than the rest, but its bark is not deeper.
    let deep = look.z * min(length(across), length(along) * 0.6);
    let to_eye = scene.eye.xyz - v.position;
    // Nobody sees it where it is smaller than some pixels.
    let near = smoothstep(1.5, 5., deep / max(min(length(dx), length(dy)), 1e-6))
        * smoothstep(0.08, 0.3, dot(normalize(to_eye), n));
    if near <= 0. {
        return Relief(flat_uv, 1.);
    }
    let a = cross(along, n);
    let b = cross(n, across);
    let to_u = a / dot(a, across);
    let to_v = b / dot(b, along);
    let view = normalize(to_eye);
    // How far the picture moves on the way from the highest to the lowest place.
    let way = -view / max(dot(view, n), 0.4) * deep * near;
    let shift = vec2(dot(way, to_u), dot(way, to_v));
    // The mesh lies a bit above the middle of the relief.
    const LEVEL = 0.6;
    let start = flat_uv - shift * (1. - LEVEL);
    let steps = mix(48., 20., max(dot(view, n), 0.));
    var depth = 0.;
    var gap_before = 0.;
    var gap = 0.;
    var low = 0.;
    loop {
        low = 1. - textureSampleGrad(surfaces, smooth_sampler, start + shift * depth, du, dv).a;
        gap = depth - low;
        if gap >= 0. || depth >= 1. {
            break;
        }
        gap_before = gap;
        depth += 1. / steps;
    }
    let back = clamp(gap / max(gap - gap_before, 1e-5), 0., 1.);
    depth = max(depth - back / steps, 0.);
    let uv = start + shift * depth;

    // What stands between here and the sun.
    let up = dot(scene.sun.xyz, n);
    var sun = 1.;
    if up > 0.02 && depth > 0.02 {
        let ray = scene.sun.xyz / max(up, 0.25) * deep * near;
        let climb = vec2(dot(ray, to_u), dot(ray, to_v)) * depth;
        var over = 0.;
        for (var i = 1; i <= 8; i++) {
            let t = (f32(i) - 0.5) / 8.;
            let high = textureSampleGrad(surfaces, smooth_sampler, uv + climb * t, du, dv).a;
            over = max(over, (high - (1. - depth * (1. - t))) * (1. - t));
        }
        sun = 1. - 0.85 * near * smoothstep(0.02, 0.16, over);
    }
    return Relief(uv, sun);
}
/// How much of the light a rough surface throws back like a mirror.
fn shine(n: vec3<f32>, look: vec3<f32>, rough: f32) -> f32 {
    let half = normalize(look + scene.sun.xyz);
    let a = max(rough * rough, 0.04);
    let nh = max(dot(n, half), 0.);
    let nv = max(dot(n, look), 0.02);
    let nl = max(dot(n, scene.sun.xyz), 0.);
    let d = nh * nh * (a * a - 1.) + 1.;
    let spread = a * a / (3.1416 * d * d);
    let hidden = 0.5 / mix(2. * nl * nv, nl + nv, a);
    let edge = 0.04 + 0.96 * pow(1. - max(dot(half, look), 0.), 5.);
    return spread * hidden * edge * nl;
}
/// `surface` has the light that gets there, the roughness, and how much sun its relief lets
/// through.
fn closed(v: Out, base: vec3<f32>, normal: vec3<f32>, surface: vec3<f32>) -> vec4<f32> {
    let n = normalize(normal);
    let look = normalize(scene.eye.xyz - v.position);
    let open = surface.x;
    // The sun does not reach the ground of cracks either, unless it stands right above.
    let into = mix(smoothstep(0.1, 0.75, open), 1., 0.25);
    let sun = sunlit(v.position, normalize(v.normal)) * into * surface.z;
    let bright = max(dot(n, scene.sun.xyz), 0.) * sun;
    let glint = shine(n, look, surface.y) * sun;
    let sky = around(n, v.color.a * open);
    let rim = around(reflect(-look, n), v.color.a * open * open)
        * 0.04 * (1. - surface.y * 0.7);
    return shown(marked(base * (SUN * bright + sky) + SUN * glint + rim, v.chosen));
}
@fragment
fn solid(v: Out) -> @location(0) vec4<f32> {
    let uv = vec2(v.uv.x, 1. - v.uv.y);
    let picture = linear(textureSample(pictures, smooth_sampler, uv).rgb) * look.x;
    let bump = textureSample(bumps, smooth_sampler, uv).xyz * 2. - 1.;
    let normal = mix(normalize(v.normal), embossed(v, bump, 1.), look.y);
    return closed(v, linear(v.color.rgb) * mix(vec3(1.), picture, look.y), normal, vec3(textureSample(surfaces, smooth_sampler, uv).rg, 1.));
}
@fragment
fn bark(v: Out) -> @location(0) vec4<f32> {
    let du = dpdx(vec2(v.uv.x, 1. - v.uv.y));
    let dv = dpdy(vec2(v.uv.x, 1. - v.uv.y));
    let seen = relief(v);
    let fine = grain_at(seen.uv, du, dv);
    let picture = linear(textureSampleGrad(pictures, smooth_sampler, seen.uv, du, dv).rgb)
        * look.x * fine.color;
    let bump = textureSampleGrad(bumps, smooth_sampler, seen.uv, du, dv).xyz * 2. - 1.
        + vec3(fine.bump, 0.);
    let normal = mix(normalize(v.normal), embossed(v, bump, 1.), look.y);
    // Plain bark has furrows along the branch.
    let rough = noise(v.uv * vec2(9., 2.5)) * 0.6 + noise(v.uv * vec2(23., 7.)) * 0.4;
    let grain = mix(vec3(0.72 + 0.5 * rough), picture, look.y);
    let surface = textureSampleGrad(surfaces, smooth_sampler, seen.uv, du, dv);
    // The bark of a trunk ends on a branch along its own cracks, and last on its highest flakes.
    var over = 1.;
    if v.ended > 0. {
        let high = surface.a + 0.25 * (dot(fine.color, vec3(1. / 3.)) - 1.) - v.ended * 1.35;
        if high < 0. {
            discard;
        }
        over = mix(1., smoothstep(-0.12, 0.1, high), min(v.ended * 5., 1.));
    }
    return closed(v, linear(v.color.rgb) * grain, normal, vec3(surface.r * over, surface.g, seen.sun));
}

fn foliage(v: Out, base: vec3<f32>, normal: vec3<f32>) -> vec4<f32> {
    let look = normalize(scene.eye.xyz - v.position);
    let n = normalize(normal);
    let facing = dot(n, scene.sun.xyz);
    // Thin parts are lit from both sides, so what shades them is looked for towards the sun.
    let open = sunlit(v.position, scene.sun.xyz * 2.);
    // Light runs around soft crowns, and through leaves that are lit from behind.
    let front = max(facing * 0.8 + 0.2, 0.);
    let through = max(-facing, 0.) * 0.45 + pow(max(dot(-look, scene.sun.xyz), 0.), 4.) * 0.5;
    // Green leaves glow yellowish, and petals in their own colour.
    let green = clamp((base.g - max(base.r, base.b)) / max(base.g, 0.001) * 4., 0., 1.);
    let glow = base * mix(vec3(1.), vec3(1.15, 1.2, 0.5), green) * through;
    let shine = pow(max(dot(n, normalize(look + scene.sun.xyz)), 0.), 24.) * 0.06;
    let light = (base * front + glow + shine) * SUN * open * mix(0.45, 1., v.color.a);
    // Petals are so thin that the sky behind them shines through, in their colour.
    let behind = base * base * around(-n, v.color.a) * 0.9 * (1. - green);
    return shown(marked(light + base * around(n, v.color.a) + behind, v.chosen));
}
@fragment
fn leaf(v: Out) -> @location(0) vec4<f32> {
    return foliage(v, linear(v.color.rgb), v.normal);
}
@fragment
fn card(v: Out, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let uv = vec2(v.uv.x, 1. - v.uv.y);
    let picture = textureSample(pictures, smooth_sampler, uv);
    let bump = textureSample(bumps, smooth_sampler, uv).xyz * 2. - 1.;
    let n = embossed(v, bump, 0.8);
    let sharp = fwidth(picture.a);
    // Seen from its edge, a card is only streaks.
    let flat_normal = normalize(cross(dpdx(v.position), dpdy(v.position)));
    let seen = abs(dot(flat_normal, normalize(scene.eye.xyz - v.position)));
    let limit = mix(1.6, 0.4, smoothstep(0.15, 0.5, seen));
    let edge = clamp((picture.a - limit) / max(sharp, 0.001) + 0.5, 0., 1.);
    if edge < 0.05 {
        discard;
    }
    let c = foliage(v, linear(picture.rgb * v.color.rgb) * look.x, n);
    return vec4(c.rgb, edge);
}

struct Shade {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
}
@vertex
fn shade(v: In) -> Shade {
    let p = faced(v.position, v.turn, scene.sun.xyz);
    return Shade(scene.light * vec4(blown(p, v.wind), 1.), v.uv);
}
@fragment
fn shade_card(v: Shade) {
    if textureSampleLevel(pictures, smooth_sampler, vec2(v.uv.x, 1. - v.uv.y), 0.).a < 0.4 {
        discard;
    }
}

struct Back {
    @builtin(position) clip: vec4<f32>,
    @location(0) at: vec2<f32>,
}
@vertex
fn backdrop(@builtin(vertex_index) i: u32) -> Back {
    let at = vec2(f32(i & 1u) * 4. - 1., f32(i >> 1u) * 4. - 1.);
    return Back(vec4(at, 1., 1.), at);
}
struct Behind {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}
@fragment
fn behind(v: Back) -> Behind {
    let far = scene.back * vec4(v.at, 1., 1.);
    let ray = normalize(far.xyz / far.w - scene.eye.xyz);
    let sky = mix(vec3(0.36, 0.4, 0.45), vec3(0.13, 0.19, 0.29), pow(max(ray.y, 0.), 0.55));
    let distance = -scene.eye.y / ray.y;
    if scene.now.w == 2. {
        let glow = exp(-dot(v.at, v.at) * 1.1);
        var wall = mix(vec3(0.016, 0.021, 0.024), vec3(0.052, 0.064, 0.068), glow);
        if ray.y < -1e-4 && distance > 0. {
            let p = scene.eye.xyz + ray * distance;
            let near = exp(-dot(p.xz, p.xz) / (scene.now.z * scene.now.z * 0.5));
            wall *= mix(1., 0.45 + 0.55 * sunlit(p, vec3(0., 1., 0.)), near);
        }
        return Behind(shown(wall), 1.);
    }
    if scene.now.w == 0. || ray.y >= -1e-4 || distance < 0. {
        return Behind(shown(sky), 1.);
    }
    let p = scene.eye.xyz + ray * distance;
    // Lines every metre, and stronger ones every ten, that fade where they are too close.
    let wide = fwidth(p.xz);
    let one = abs(fract(p.xz - 0.5) - 0.5) / max(wide, vec2(1e-5));
    let ten = abs(fract(p.xz / 10. - 0.5) - 0.5) * 10. / max(wide, vec2(1e-5));
    let thin = (1. - min(min(one.x, one.y), 1.)) * clamp(0.25 - max(wide.x, wide.y), 0., 0.25) * 0.5;
    let thick = (1. - min(min(ten.x, ten.y), 1.)) * clamp(2.5 - max(wide.x, wide.y), 0., 1.) * 0.16;
    let earth = vec3(0.115, 0.112, 0.105) * (0.93 + 0.14 * noise(p.xz * 3.));
    let light = SUN * scene.sun.y * sunlit(p, vec3(0., 1., 0.)) * 0.62 + SKY * 0.55;
    let ground = (earth + vec3(max(thin, thick)) * 0.55) * light;
    let haze = 1. - exp(-distance / (scene.now.z * 9. + 25.));
    let clip = scene.view * vec4(p, 1.);
    return Behind(shown(mix(ground, sky, haze)), clip.z / clip.w);
}
