# Status

As of 22 December 2026.

## Works

- **Generators.** All thirteen kinds with every setting in [settings.md](settings.md), 45 presets, twelve examples. Meshes from OBJ files.
- **Textures.** Six barks and eight sets of leaves (colour, relief, holes), with a tint, in the viewport, in the pictures of cards and in both exports. Pictures of your own as PNG or JPEG.
- **Editor.** Library with search; hierarchy with connecting, moving, copying, deleting, hiding and a picker; details with sliders, variance, curves, colours and reset; undo for everything; a viewport with sun, shadows, ground, wind, and marking of what a generator made; five qualities; open and save.
- **Export.** glTF with one level or all four, with colours, light, wind, textures and the pictures of cards; OBJ with its materials and pictures. With and without a window.

## Checked

- All tests on macOS (Apple M4). A window that is left alone draws nothing.
- An oak with four levels opened in Blender: all meshes valid, right size, colours, three sets of texture coordinates, pictures found.
- The oak and the old stump rendered in Blender with their textures, from glTF and from OBJ. That showed that leaves faced backwards and came out dark, which is fixed and has a test.

## Not checked

- **Linux and Windows.** CI is set up, but has not run, as the repository is not on GitHub yet. Nobody has seen the window there.
- Unity, Unreal and Godot. No exported plant has been opened in them.
- Files from other programs, large models, and long use by people.
- Patents; see [PROJECT.md](../PROJECT.md).

## Open

- The relief of your own pictures is guessed from their brightness; a file with normals cannot be chosen yet.
- A leaf that is cut out badly keeps its edge; there is no tool for that here.
- Textures have no roughness and no translucency, which leaves in the sun would need in other programs. The faint pattern of plain bark in the viewport is not exported.
- One texture stretches over a branch and the thin twigs alike; every generator has a tiling of its own instead.
- Hollows do not cut the bark open; they are dark, not deep.
- The materials and pictures of an OBJ file are left out, and glTF files cannot be used as meshes yet.
- Joints show an edge from very near.
- OBJ has no wind and one level. Few programs read its colours of corners, so parts without a texture have one colour each.
- Cards of long twigs look like ribbons from the side; *Planes* 2 helps, at twice the triangles.
- The oak has half a million triangles at High, as every leaf is there. For a game, set its twigs to cards *always*.
- Curves are always smooth; the switch in the curve editor that makes them straight has no effect.
- Drawing the pictures of cards takes most of the time at High (214 ms for the maple). It uses up to four cores.
