# Astra Tree for Godot

Wind, light through leaves and levels of detail for exported plants. Tried with Godot 4.7.2 on macOS, with the Forward+ renderer.

1. Copy `addons/astra_tree` into the `addons` folder of your project.
2. Switch it on under *Project > Project Settings > Plugins*.
3. Export a plant as `.glb` and drop it into the project. That is all: the plugin knows plants from Astra Tree and leaves other scenes alone. Those that were there before need *Reimport*, and files from versions before this plugin have to be exported again.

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
- `importer.gd` puts them on the plant, shows each level at its distance, and switches off Godot's own simplification, as plants have their own levels.
