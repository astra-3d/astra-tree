# Astra Tree for Unity

Choose *Export for Unity…* in Astra Tree and save the plant anywhere in the `Assets` of your project. It puts an importer and two shaders into `Assets/AstraTree` and the plant where you chose, as `NAME.astraplant`. Unity turns that into a prefab: drag it into the scene. No other package is needed.

Tried with Unity 6000.6 on macOS, with URP 17.6 and with the built-in pipeline, both in linear colour. HDRP is not supported, and URP before 17.1 (Unity 6.1) gets the shader for the built-in pipeline, which does not work there.

![Sakura in Unity, with URP](../../docs/images/unity.png)

The plant has an LOD group with four levels, wind in the vertex shader, light through its leaves, and room in the second texture coordinates for baked light. In the inspector of the file:

| | |
|---|---|
| Wind | how strong it blows, from 0 to 1 |
| Level Distance | higher keeps the fine levels longer. At 1 they change 2.5, 6 and 14 times the size of the plant away, at a field of view of 60° |
| Compress Textures | BC7, or ASTC on phones |

`_Wind` and `_WindDirection` are properties of the materials, for a game that changes the weather. For smooth edges of leaves, switch on MSAA.

Exporting again renews the files in `Assets/AstraTree`, but not those that you changed. Plants from scripts: `astra-tree MODEL.astree --for unity --export PROJECT/Assets/NAME.astraplant`.
