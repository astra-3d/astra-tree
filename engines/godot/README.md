# Astra Tree for Godot

Wind, light through leaves and levels of detail for exported plants. Tried with Godot 4.7.2 on macOS, with the Forward+ renderer.

Choose *Export for Godot…* in Astra Tree and save the plant anywhere in your project. That is all: it puts shaders and scripts into `addons/astra_tree`, and the plant is ready when Godot has imported it. Exporting again renews those files, but not the ones that you changed.

Plants from scripts: `astra-tree MODEL.astree --for godot --export PROJECT/NAME.glb`.

## Settings

With the plugin switched on (*Project > Project Settings > Plugins*) there are settings for plants, and it also sets up those that were exported as plain glTF. It is not needed otherwise.

In the *Import* dock of a plant:

| | |
|---|---|
| Wind | how strong it blows, from 0 to 1 |
| Level Distance | higher keeps the fine levels longer. At 1 they change 2.5, 6 and 14 times the size of the plant away |

`wind_strength` and `wind_direction` are also parameters of the materials, for a game that changes the weather. `through` in those of leaves says how much light comes through.

![Sakura in Godot, with the plugin](../../docs/images/godot.png)

## What it does

Without it a plant looks right from the front, but the backs of leaves are almost black, and nothing moves. Godot turns normals around at the back of a sheet, and glTF has no light through leaves that Godot reads.

- `foliage.gdshader` keeps the normals, lets light through and smooths the edges of cards. For smooth edges, switch on MSAA 3D.
- `bark.gdshader` has colour, relief, roughness and shade in cracks.
- `wind.gdshaderinc` is the wind of [docs/wind.md](../../docs/wind.md). Shadows move along.
- `setup.gd` puts them on the plant, shows each level at its distance, and switches off Godot's own simplification, as plants have their own levels.
