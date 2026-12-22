# What SpeedTree does

Notes from its public documentation (version 10, as of December 2026), in our own words, to know what people who make plants expect. Nothing here was taken from the program, its files or its samples, none of which we have looked at. "SpeedTree" is a trademark; this project has nothing to do with it.

## How it thinks

A plant is a hierarchy of **generators**, which create **nodes**: a branch generator has one node for each branch. A generator has one parent and any number of children. Properties live in the generator; a node can differ from it. There are three ways to work: on generators, on single nodes, and freehand, where branches are drawn and bent with the pointer.

A **property** has a value, a variance, a curve over the parent and, for many, a profile curve along the part itself. Most of the craft is in these curves.

## Generators

| Family | Generators |
|---|---|
| Main | Tree, Branch, Leaf mesh, Batched leaf, Frond, Zone, Vine, Card, Base, Reference |
| Decoration of bark | Cap, Decal, Fin, Knot, Shell |
| Scans | Mesh, Mesh converter, Mesh detail, Stitch, Target |
| Older ones | Spine, Subdivision, Cage, Leaf, Proxy |

- **Zone** is an area on which others grow. **Base** scatters its children on objects of the scene. **Reference** marks other places in the hierarchy where the same generator appears. **Card** makes leaves that always face the camera. **Batched leaf** makes very many leaves quickly, which cannot be edited one by one.
- **Cap** closes broken ends, with a lip and rings. **Knot** moves bark in and out. **Fin** stands off the bark: ridges, or peeling strips. **Shell** covers a branch with a second skin, such as moss.
- **Stitch** joins a scanned trunk with grown branches. **Target** marks exact places on a scan where others grow.
- **Proxy** stood for whole trees in a forest scene. Building worlds was removed in version 8.

## Where parts grow

Modes of generation: a fixed number, a number per length, by distance, by the angles of leaf arrangement, by splitting in two, filling an area, one per parent, and an older mode by frequency. Around them: first and last place, clip, several passes, rotation and position with steps, sink, pruning, knockout by chance, masks, and placing by click.

## What branches can do

Length with limits, start angle and roll, forces of gravity and of direction, straightening towards the ancestor, parent curl, zigzag, noise early and late along the branch, jinks, breaking, splits and extensions. Pruning inside the crown, above, below and at the ground. Lengths can follow a shape drawn around the tree. Radius is a number plus a share of the parent, and thin branches can be left out by the ratio to their length. Joints can be blended by geometry (welding) or, with subdivision surfaces, are one mesh.

## Leaves and light

Leaves have a size, a cross, a fold, curl, twist and noise, an anchor, an influence of the sky, and normals puffed up around the crown. They can avoid each other by collision, and foliage in the shade can be pruned. Seasons tint, let droop and drop leaves.

## Games

- **Levels of detail** go down smoothly by curves for branches, fronds and leaves; leaves that stay grow. Billboards end the row.
- **Clusters**: a twig is modelled, rendered flat from above into textures, and brought back as a card with cut-out mesh. This is a separate trip out of the model and back.
- **Wind for games** ("fan"): a shared motion of the whole tree, a motion of branches with some independence, and ripples on leaves, with gusts and response times. A wizard sets it by kind of plant.
- Textures go into atlases; formats and packing can be scripted. Exports to Unity, Unreal, an SDK, and FBX; collision shapes and lightmap coordinates.

## Film

Subdivision surfaces, displacement, higher resolution, wind and growth as animation, export to the usual programs and as FBX, Alembic and USD.

## The window

Up to four viewports in the middle; the **generation editor** with the hierarchy as connected icons; the **property bar** with a filter; the **asset bar** for materials, meshes and masks; a **timeline** for wind, growth and seasons; an output log. Tab changes between generators and nodes, F frames the selection.

New in version 10: the vine generator, cutting in freehand mode, rigging of meshes, and pruning by shade.

## What we do differently, and why

| There | Here |
|---|---|
| 20 generators, and 5 older ones kept for old files | Thirteen kinds and presets |
| Cards through an export and an import | A switch on a branch |
| Wind weights by wizard and painting | From length and thickness, in metres |
| Different programs or editions for games and film | One model, five qualities |
| Closed formats and a subscription | Text files, MIT or Apache-2.0 |

What is better there today, honestly: materials and scans, welded joints, decorations of bark, shapes and forces, editing by hand, seasons and growth, and many years of finished plants.

## Sources

- [SpeedTree Modeler 10 documentation](https://docs.unity.com/en-us/speedtree-modeler/10), read page by page in December 2026.
- J. Weber, J. Penn: *Creation and Rendering of Realistic Trees*, SIGGRAPH 1995.
- A. Runions, B. Lane, P. Prusinkiewicz: *Modeling Trees with a Space Colonization Algorithm*, 2007.
- W. Palubicki et al.: *Self-organizing Tree Models for Image Synthesis*, SIGGRAPH 2009.
- W. Wang et al.: *Computation of Rotation Minimizing Frames*, ACM TOG 2008.
- *GPU Gems 3*, chapters 6 (wind on trees) and 16 (vegetation in Crysis).

Other generators we know of. Of those under the GPL we have only seen the front pages, never the code, which must stay so:

| Project | Licence |
|---|---|
| [modular_tree](https://github.com/GoodPie/modular_tree), [Easy-Tree](https://github.com/jacobcjohnston/Easy-Tree), tree-gen, arbrume | GPL-3.0 |
| arbaro | GPL-2.0 |
| ez-tree, cosmo_tree_gen, telperion | MIT |

What the front pages of the first two say people want: trees by nodes, several functions chained along a trunk, presets by kind, and export with levels of detail to a game.
