# Architecture

## The picture

```
 my-tree.astree (JSON)
        │  read and checked
        ▼
 ┌─────────────┐  Model: generators, settings, curves, seed
 │ tree-model  │  the table of all properties, presets, examples
 └──────┬──────┘
        ▼
 ┌─────────────┐  Plant: parts and the points of branches
 │ tree-grow   │  the same at every quality
 └──────┬──────┘
        ▼
 ┌─────────────┐  Mesh: corners with colour, light and wind;
 │ tree-mesh   │  pictures of cards
 └──────┬──────┘
        ├──────────────────────────────┐
        ▼                              ▼
 ┌─────────────┐               ┌──────────────┐  window, viewport,
 │ tree-export │◄──────────────│  astra-tree  │  command line
 └─────────────┘  .glb  .obj   └──────────────┘  (Astra, wgpu)
```

A crate knows only the ones above it in this picture, which `crates/astra-tree/tests/layers.rs` checks. All but the last need no window, no graphics card and no files, so an engine can grow plants with them while a game runs.

| Crate | Owns | Uses |
|---|---|---|
| `tree-texture` | the bundled pictures of bark and leaves, and how to read them. Used by all but `tree-grow`; not in the picture above | png, zune-jpeg, libm |
| `tree-model` | the document, properties, curves, presets, examples, file format, pictures and meshes from files | serde, base64 |
| `tree-grow` | the skeleton: where parts are, which way they point, how thick they are, how far they swing | glam, libm |
| `tree-mesh` | triangles at five qualities, pictures of cards, shade, normals, wind in corners | glam, libm |
| `tree-export` | glTF and OBJ | serde_json, png |
| `astra-tree` | the editor and the command line | astra, wgpu through astra |

## Model

A model is a tree of **generators**. Each has a kind, a parent and settings, and makes **parts** on every part of its parent: "Twigs" on "Boughs" puts twigs on each bough. A model holds only what differs from the defaults, so files are short and new settings do not break old files.

All settings are in one table (`properties.rs`): name, section, range, unit, default, what it does, and whether it varies or has curves. The editor builds its panel from it, files are checked against it, `docs/settings.md` is written from it, and tests walk through it. A new setting is a line there and the code that uses it.

A number can have:

- **variance**: parts differ by chance, as a share of the number;
- a curve **over the parent**: from the first to the last place on it, such as boughs that get shorter towards the top;
- a curve **from base to tip**: along the part itself, such as a trunk that gets thinner.

Curves are smooth and never leave the range between their points.

**Files** (`.astree`) are JSON with a format number. Reading checks everything, as models can come from anyone: kinds that cannot grow on each other, circles, unknown settings and numbers out of range are errors with a sentence for people. There are no scripts in a model.

## Growing

`grow(&Model, Limits) -> Plant` goes through the generators from the ground up. For each it walks over the parts of the parent and makes new ones; parts of one generator lie next to each other in memory.

**Random numbers are looked up, not drawn.** Every part has a key made from the key of its parent, its generator and its number. A random number is a hash of the key and the name of the setting. So changing the leaves does not move a twig, and a tenth bough does not change the first nine. The common way, a stream of random numbers, changes everything after the first difference.

**The same bits on every system.** Sine and square root of the system differ between Linux, Windows and macOS in the last bits, which is enough to grow another branch. The core uses `libm` and plain scalar arithmetic. A test compares fingerprints of all examples, on all three systems in CI.

**A branch** is a line of points, each with a position, a direction, a radius, a length so far and a swing. Its frame turns as little as possible from point to point (rotation-minimizing frames, Wang et al. 2008), so bark does not twist. Gravity, gnarl, curl and zigzag turn the frame step by step. [nodes.md](nodes.md) has the methods of each kind.

**Limits** stop a model that asks for billions of parts: one million parts, eight million points. The plant is then marked as cut, and the editor says so.

## Meshes

`mesh(&Model, &Plant, Quality) -> Mesh`. The skeleton is grown once; quality only decides how it is covered.

| Quality | Branches | Leaves | Cards set to *far* | For |
|---|---|---|---|---|
| Cinematic | finest, 1.75 × sides | outline with extra rows | grown out | film, close views |
| High | as set | full outline | grown out | near |
| Medium | 0.65 × sides | 60%, larger, folded | pictures | some distance |
| Low | 0.4 × sides | 30%, larger still, flat | pictures | far |
| Billboard | | | | 16 triangles with two pictures of the whole plant |

Leaves that go make the others larger, so the crown stays as full. Points of a branch are left out where the line stays close enough to the full one (as Douglas and Peucker do it), so straight pieces cost little.

**Drawn limbs.** `tree-grow::trace` turns limbs that grew into points of drawn ones, and bends one with all that is on it. While someone draws, only the limbs and the wood below them are grown again with every move of the pointer; the plant follows when the button is let go.

**Stamps.** A stamp is a place on a branch, by its key, with an angle around it and a width. `tree_mesh::locate` finds that place for a point on the mesh, also on sculpted trunks. Its part has a number that no part made by chance can have.

**The brush.** A dab is a ball that hangs on a limb, by the key of that branch. While a generator is grown, the dabs on its parents give a density at every place: below 1 some parts are left out, above 1 some are doubled up, always by chance that is looked up. Dabs for colour, size and direction change a part after it was made; colours are kept beside the parts, as they are no part of the skeleton.

**Cards.** For a generator with cards, a few of its branches are chosen, and everything on them is drawn into an atlas: colour with opacity, and normals. The drawing is done on the processor, so it works without a graphics card and gives the same picture everywhere. Every branch then becomes a small sheet of triangles that follows its bend and shows the picture of the branch most like it.

**What a corner knows** (60 bytes):

| | |
|---|---|
| position, normal, texture coordinates | metres, Y up |
| colour | the colour of its part, with the light that reaches it in the fourth channel |
| wind | sway, swing, flutter, phase: see [wind.md](wind.md) |

**Light and normals of the whole crown.** The box around a plant is divided into 20 × 20 × 20 cells. Each knows how much foliage it holds, and light gets weaker on its way through them. Leaves can also take part of their normal from the shape of the crown (*Soft light*), which makes it look round and calm instead of noisy.

## Editor

The window comes from Astra Terrain: title bar, toolbar, **library** at the left, **viewport** above the **hierarchy** in the middle, **details** at the right, status bar. Panels can be resized and closed, and the panels get narrower in small windows.

```
 editor.rs     the window: layout, shortcuts, starting the worker
 document.rs   the model with undo, selection, file; every edit goes through it
 grower.rs     threads that grow and mesh, and paint the pictures of nodes; only the newest wish counts
 viewer.rs     the 3D view on the GPU, viewer.wgsl its shaders
 library.rs  hierarchy.rs  materials.rs  details.rs  overlay.rs  bars.rs   the panels
 files.rs      open, save, export
 design.rs  icons.rs  parts.rs   colours, text styles, icons, small controls
```

**An edit** changes the model in `document.rs`, which puts the old one on the history (changes of one setting within a moment are one step). The window compares the model with the one it last sent, without names and places of cards, and sends it to the worker. The worker always takes the newest model and drops older ones, so dragging a slider never builds a queue. The window stays usable meanwhile, and rests when nothing moves.

**The viewport** draws a sun with a soft shadow map, light from sky and ground, light through leaves, cards with smooth edges (alpha to coverage, four samples), a ground with a grid of metres, and the wind of `wind.md`. Its shaders read the same corners that are exported.

**Textures.** A bundled picture is divided by the mean colour of its photo. Corners carry the colour, from the photo or tinted, and what is seen is corner × picture ÷ level. So one picture serves every colour, and shade and wind stay in the corners. In a file nothing may be brighter than white, so an export multiplies the picture with the brightest colour of its corners and divides the corners by it. Sections of a mesh say which texture they have. Pictures of people are made the same way when a model is read: checked for size before memory is taken, made smaller, divided by their mean, with normals guessed from their brightness.

## Without a window

`astra-tree model.astree --seed 7 --quality Medium --export out.glb` runs the core only. `--levels` writes High, Medium, Low and Billboard into one file.

## Safety

No `unsafe` code in the workspace, no scripts in models, all input checked, limits on size, and files are written next to the old one and then moved over it, so a crash does not leave half a file.

## How it is tested

- Every setting must change the plant or its mesh, in models that have some of everything.
- An edit leaves everything alone that it is not about.
- Fingerprints of all examples, for equal plants on all systems.
- Meshes: no broken numbers, triangles face outwards, cheaper at each step down, connected parts move together in the wind.
- Textures: every cell holds a leaf, edges are empty, and pictures get back the colour of their photo.
- Exported files are read again and their parts compared.
- The window: every control has a name for screen readers.
- CI runs all of it on Linux, macOS and Windows.

## Speed

Measured with `cargo run --release -p tree-mesh --example timing` on an Apple M4 (10 cores, 16 GB, macOS 27) on 2026-12-22, median of five. Only the pictures of cards use more than one core:

| Plant | Parts | Grow | Cinematic | High | Medium | Low | Billboard |
|---|---|---|---|---|---|---|---|
| Oak (2026-12-23) | 96 419 | 16.3 ms | 4 696 k, 2 068 ms | 38 552, 626 ms | 14 975, 210 ms | 6 958, 109 ms | 16, 490 ms |
| Sakura (2026-12-23) | 7 457 | 1.0 ms | 1 431 k, 3 336 ms | 36 478, 905 ms | 10 410, 270 ms | 4 683, 113 ms | 16, 229 ms |
| Spruce | 292 580 | 26 ms | 2.50 M, 99 ms | 839 k, 48 ms | 16 611, 41 ms | 14 088, 14 ms | 16, 238 ms |
| Game maple | 7 628 | 0.8 ms | 10 865, 223 ms | 5 280, 214 ms | 2 563, 55 ms | 1 322, 16 ms | 16, 116 ms |
| Low-poly tree | 25 | under 0.1 ms | 6 499, 1.2 ms | 1 624, 0.9 ms | 476, 0.8 ms | 385, 0.7 ms | 16, 69 ms |

Triangles and the time for the mesh. What takes long is drawing the pictures of cards, at 2048 × 2048 for High, up to four at a time.
