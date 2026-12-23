# Wind

Every corner of a mesh has four numbers for the wind. With them a vertex shader can move the plant without bones, textures or knowledge of its branches.

| | Meaning | glTF |
|---|---|---|
| sway | how far this place moves when the whole plant bends | `TEXCOORD_1.x` |
| swing | how far it moves with its branch | `TEXCOORD_1.y` |
| flutter | how far it trembles by itself | `TEXCOORD_2.x` |
| phase | when, from 0 to 1, so that branches do not move in step | `TEXCOORD_2.y` |

The first three are **metres at full wind**. A shader only has to multiply them with a direction and a strength from 0 to 1. Because they are metres, a bush and a giant tree can use one shader with one set of numbers.

## Where the numbers come from

- **Sway** is the setting of the Tree × the height of the plant × h², where h is how high a place is, from 0 at the ground to 1 at the top. The foot stands still.
- **Swing** starts with what the parent has at that place and grows along the branch. How much is *Swing* × length × slenderness², where slenderness is length ÷ radius ÷ 100, at most 1. Thick boughs hardly move and thin twigs do, without painting weights.
- **Flutter** grows from the stalk of a leaf to its tip.
- **Phase** is the same for a branch and everything that grows on it as far as it swings, so nothing comes apart.

A test checks that parts move with the place they are attached to.

## A shader

This is what the viewport does (`crates/astra-tree/src/editor/viewer.wgsl`):

```wgsl
fn blown(p: vec3<f32>, wind: vec4<f32>, to: vec3<f32>, strength: f32, t: f32) -> vec3<f32> {
    let side = vec3(-to.z, 0., to.x);
    let gust = 0.6 + 0.25 * sin(t * 0.7) + 0.15 * sin(t * 1.9 + 1.);
    let turn = wind.w * 6.2832;
    let whole = to * gust + side * 0.12 * sin(t * 1.1);
    let branch = to * (0.35 + 0.5 * sin(t * 1.7 + turn))
        + side * 0.4 * sin(t * 1.3 + turn * 2.)
        + vec3(0., 0.35 * sin(t * 2.3 + turn * 3.), 0.);
    let leaf = vec3(
        sin(t * 7.1 + p.x * 9. + p.y * 5.),
        sin(t * 8.3 + p.y * 7. + p.z * 11.),
        sin(t * 6.7 + p.z * 8. + p.x * 6.),
    );
    return p + (whole * wind.x + branch * wind.y * gust + leaf * wind.z * gust) * strength;
}
```

`p` is the place in the plant in metres with Y up, `to` a direction of length 1 along the ground, `t` seconds. In a game, let `t` differ from tree to tree, or a forest moves as one.

## Cards that face the viewer

Corners of such cards have two more numbers, `turn`: how far to the right and up of the middle of the card they are, in metres. In glTF they are `TEXCOORD_3`, which is only there if the plant has such cards; for all other corners they are zero. The card is stored as if seen from +Z, so without a shader it is an ordinary card that stands still.

```wgsl
fn faced(p: vec3<f32>, turn: vec2<f32>, eye: vec3<f32>) -> vec3<f32> {
    if all(turn == vec2(0.)) {
        return p;
    }
    let middle = p - vec3(turn, 0.);
    let to = eye - middle;
    let right = normalize(cross(vec3(0., 1., 0.), to) + vec3(1e-5, 0., 0.));
    let up = normalize(cross(to, right));
    return middle + right * turn.x + up * turn.y;
}
```

`eye` is the camera in the space of the plant. Turn first, then add the wind. For shadows, turn the card to the light instead.

## Watch out

- Some programs turn the second texture coordinate around when they import (`y` becomes `1 - y`), Blender among them. If the foot of a tree moves in the wind, turn it back.
- Some engines drop texture coordinates that no material uses. Switch that off for plants.
- Leaves are single sheets with normals that point out of the crown. Draw both sides, and if the foliage looks dark in places, do not turn the normals around on the back.
- The billboard has the same numbers, but bends stiffly. At its distance that does not show.
- Stretching: corners move straight, not in an arc. At full wind a swinging twig gets slightly longer.

The exports for [Godot](../engines/godot/README.md) and [Unity](../engines/unity/README.md) bring shaders with all of this, and that for [Unreal Engine](../engines/unreal/README.md) should. Godot has two traps of its own: normals are turned around at the back of a sheet, and `CUSTOM0` has only two numbers where no card faces the viewer.
