# Project

## Goal

A free tool with which one person can make every plant of a game or a film, and that a studio can put into its build. It should be to trees what Astra Terrain is to landscapes.

1. **The whole range in one model.** Low-poly, stylized, game trees with cards and levels of detail, and film trees are settings of the same generators, not different workflows.
2. **Wind from the start.** Every corner of every mesh knows how it moves.
3. **Fast.** Changing a setting shows the new plant at once.
4. **Open and safe.** MIT or Apache-2.0, files that people can read, and no code that runs from a model someone sent you.
5. **The same on Linux, Windows and macOS**, with a window and without.

## Not goals

- Reading or writing SpeedTree files, or copying its interface or names. The ideas of the field are free; its formats and brand are not ours.
- Simulating biology. A setting is there because it changes how a plant looks.
- Being a general modelling program or a renderer.

## The road

| Step | What | State |
|---|---|---|
| 1 | Core: model, growing, meshes at five qualities, cards, wind data, glTF and OBJ | done |
| 2 | Editor: library, viewport with sun and wind, hierarchy, details, export | done |
| 3 | **Nodes**: caps, knots, shells, fins, zones, references, your own meshes, cards that face the viewer | done |
| 4 | **Materials**: bark and leaf textures (colour, opacity, normal) from a free library and from your own pictures: done. Roughness and translucency; leaf outlines cut from a picture; atlases that hold them: next | partly |
| 5 | **Engines**: wind shaders and import scripts for Astra Engine, Godot, Unity and Unreal; octahedral billboards; pivots for wind in textures; collision capsules. Godot and Unity have their export; that for Unreal is not tried | partly |
| 6 | **Joints and detail**: branches welded into one skin; hollows that cut the bark open; glTF files as meshes | |
| 7 | **Surroundings**: growing towards light and into a given shape, around obstacles and along walls, less foliage in the shade | |
| 8 | **By hand**: drawing, bending, choosing many, cutting limbs: done. Editing single twigs and leaves: next | partly |
| 9 | **Film**: seasons, falling leaves, growth over time, USD and Alembic with animation | |
| 10 | **Together**: Astra Terrain scatters the plants, Astra Engine draws forests of them | |

[docs/nodes.md](docs/nodes.md) lists the planned generators.

## Risks

| Risk | What we do |
|---|---|
| The bundled textures cover few species | Pictures of your own work too |
| Patents on methods for plants, wind or billboards. **Not searched for yet.** | We use published methods and our own; a search belongs before a 1.0 |
| "Tree" tools under the GPL are easy to look into | The clean room rule in `CLAUDE.md`; sources we used are listed in `docs/speedtree-reference.md` |
| Linux and Windows are not tested by hand | The tests run on all three once the repository is on GitHub; somebody has to look at the window there |
| Engines read glTF differently | Each engine gets a tested example in step 5; so far Blender, Godot and Unity were tried |

## Open questions

- Whether levels of detail should also be written with the glTF extension `MSFT_lod`; today they are objects named `_LOD0` and so on.
- Whether the parts of the editor that Astra Terrain and Astra Tree share should become a crate of Astra. Today they are copies.
