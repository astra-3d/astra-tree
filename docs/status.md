# Status

As of 23 December 2026.

## Works

- **Generators.** All fourteen kinds with every setting in [settings.md](settings.md), 50 presets, fourteen examples. Every plant can be smooth, faceted or made of cubes. Meshes from OBJ files.
- **Textures.** Six barks, moss and eight sets of leaves (colour, relief, holes), with a tint, in the viewport, in the pictures of cards and in both exports. Pictures of your own as PNG or JPEG.
- **Editor.** Library with search and groups that fold; hierarchy with connecting, moving, copying, deleting, hiding and a picker; details with sliders, variance, curves, colours and reset; materials as nodes on a page of their own; undo for everything; a viewport with sun, shadows, ground, wind, and marking of what a generator made; tools to select many points or limbs, with a lasso too, and to draw, move, rotate, stretch, thicken, smooth, copy and cut them, and to roll them around themselves; a brush for the density, colour, size and direction of twigs and leaves; five qualities; open and save.
- **Export.** glTF with one level or all four, with colours, light, wind, textures and the pictures of cards; OBJ with its materials and pictures. With and without a window.

## Checked

- All tests on macOS (Apple M4). A window that is left alone draws nothing.
- An oak with four levels opened in Blender: all meshes valid, right size, colours, three sets of texture coordinates, pictures found.
- The oak and the old stump rendered in Blender with their textures, from glTF and from OBJ. That showed that leaves faced backwards and came out dark, which is fixed and has a test.

## Not checked

- **Linux and Windows.** All tests pass there in CI, but nobody has seen the window.
- Unity and Unreal. No exported plant has been opened in them. Godot 4.7.2 was tried on macOS with the [plugin](../engines/godot/README.md): Sakura, Oak, Birch, Spruce and a maple with cards that face the viewer. Not tried there: its Mobile and Compatibility renderers, forests, and speed.
- Files from other programs, large models, and long use by people.
- Patents; see [PROJECT.md](../PROJECT.md).

## Open

- A limb is drawn at one distance from the camera and gets its depth by turning the plant and bending it. Single twigs and leaves cannot be chosen by hand, only changed with the brush; fronds and vines not even that. Where twigs are cards, those from which leaves were brushed away still show a picture with leaves, and more than 256 branches of a generator cannot be drawn.
- Only branches and leaves wear materials, not fronds, vines or other kinds. A material can use one picture of your own, that of its generator, and materials cannot be moved from one model to another.
- The relief of your own pictures is guessed from their brightness; a file with normals cannot be chosen yet.
- A leaf that is cut out badly keeps its edge; there is no tool for that here.
- Textures have no roughness and no translucency, which leaves in the sun would need in other programs. The faint pattern of plain bark in the viewport is not exported.
- One texture stretches over a branch and the thin twigs alike; every generator has a tiling of its own instead.
- Hollows do not cut the bark open; they are dark, not deep.
- The materials and pictures of an OBJ file are left out, and glTF files cannot be used as meshes yet.
- A canopy hides the twigs inside it but does not remove them, so they still cost triangles. It moves with its own branch only, so twigs that swing far may come out in a storm.
- Leaves of cubes are uneven, so few of their faces can be joined: smaller blocks and *Ragged leaves* cost the most triangles. There is no file format of voxel programs yet.
- Joints show an edge from very near.
- OBJ has no wind and one level. Few programs read its colours of corners, so parts without a texture have one colour each.
- Cards of long twigs look like ribbons from the side; *Planes* 2 helps, at twice the triangles.
- Curves are always smooth; the switch in the curve editor that makes them straight has no effect.
- Drawing the pictures of cards takes most of the time at High (214 ms for the maple). It uses up to four cores.
