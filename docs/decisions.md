# Decisions

| Date | Decision | Reason |
|---|---|---|
| 2026-12-22 | Six kinds of generators and a library of presets, instead of one generator for every kind of thing. | People look for "Palm frond", not for a generator with the right settings; the program stays small. |
| 2026-12-22 | A strict hierarchy: one parent, many children. Drawn with the node editor of Astra. | A plant is one. A free graph would allow connections that mean nothing. |
| 2026-12-22 | Core crates without a window or GPU. | Astra Engine and build machines need to grow plants too. |
| 2026-12-22 | Random numbers are a hash of part and setting. | An edit changes only what it is about. |
| 2026-12-22 | Own mathematics (`libm`, scalar glam) for equal bits on every system. | A model in version control must not give a team two different trees. It costs some speed, which was not measured. |
| 2026-12-22 | One skeleton for all qualities. | Levels of detail that grow differently jump when they change. |
| 2026-12-22 | Cards are a switch on a branch; the program draws the pictures, on the processor. | No trip through another file, and exports work on machines without a graphics card. |
| 2026-12-22 | Wind in the corners as metres, from length and thickness. | Works in every engine without a plugin and without painting. Rotation around pivots looks better in storms and is planned as an addition. |
| 2026-12-22 | Joints are hidden by normals at first, not welded. | Costs nothing and works at every quality. Welding needs a method that never makes holes. |
| 2026-12-22 | JSON for models, only with what differs. No scripts in them. | Can be read, compared and merged; a model from a stranger cannot do harm. |
| 2026-12-22 | glTF first, then OBJ. Levels are objects named `_LOD0` and so on. | glTF is open and every engine reads it. |
| 2026-12-22 | Never read code under the GPL, also that of the add-ons that people recommend. | The licence is MIT or Apache-2.0, for games that are sold too. |
| 2026-12-22 | The viewport's pictures of cards get smaller versions that are slightly fuller than the average. | Thin twigs vanish otherwise at a distance. Engines have settings for the same. |
| 2026-12-22 | The window's parts are copied from Astra Terrain. | A shared crate needs two users first to know its shape. Now there are two. |
