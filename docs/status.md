# Status

As of 22 December 2026.

## Works

- **Generators.** All thirteen kinds with every setting in [settings.md](settings.md), 39 presets, twelve examples. Meshes from OBJ files.
- **Editor.** Library with search; hierarchy with connecting, moving, copying, deleting, hiding and a picker; details with sliders, variance, curves, colours and reset; undo for everything; a viewport with sun, shadows, ground, wind, and marking of what a generator made; five qualities; open and save.
- **Export.** glTF with one level or all four, with colours, light, wind and the pictures of cards; OBJ with its material and picture. With and without a window.

## Checked

- All tests on macOS (Apple M4). A window that is left alone draws nothing.
- An oak with four levels opened in Blender: all meshes valid, right size, colours, three sets of texture coordinates, pictures found.

## Not checked

- **Linux and Windows.** CI is set up, but has not run, as the repository is not on GitHub yet. Nobody has seen the window there.
- Unity, Unreal and Godot. No exported plant has been opened in them.
- Files from other programs, large models, and long use by people.
- Patents; see [PROJECT.md](../PROJECT.md).

## Open

- **No textures** of your own. Bark in the viewport has a faint pattern that is not exported. This is what most separates the pictures from those of paid tools, and the next step.
- Hollows do not cut the bark open; they are dark, not deep.
- The materials and pictures of an OBJ file are left out, and glTF files cannot be used as meshes yet.
- Joints show an edge from very near.
- OBJ has no wind, no colours of corners and one level.
- Cards of long twigs look like ribbons from the side; *Planes* 2 helps, at twice the triangles.
- The oak has a million triangles at High because of the outline of its leaves. For a game, set its leaves to *folded* or its twigs to cards *always*.
- Curves are always smooth; the switch in the curve editor that makes them straight has no effect.
- Drawing the pictures of cards takes most of the time at High (227 ms for the maple) and uses one core.
