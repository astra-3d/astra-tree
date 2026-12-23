# Astra Tree

An open-source editor for trees and plants, for games and film. You connect a few generators (trunk, boughs, twigs, leaves) and it grows the plant, from a low-poly tree with a few hundred triangles to a film tree with millions, with wind and levels of detail built in.

![Astra Tree: library, viewport with an oak, hierarchy and details](docs/images/astra-tree.png)

It is built with [Astra](https://github.com/astra-3d/astra-gui), a GUI framework in pure Rust, and is the sister of [Astra Terrain](https://github.com/astra-3d/astra-terrain).

![An old cherry in blossom](docs/images/sakura.png)

![An old Scots pine](docs/images/pine.png)

![Example plants, from realistic to low-poly](docs/images/examples.png)

## What it does

- **Fourteen kinds of generators** that grow on each other, with 50 presets: branches, vines, fronds, leaves and blobs; canopies, which make one chunky crown of a whole branch; caps, knots, moss, snow, mushrooms and peeling bark that fit the trunk; zones to scatter on, references, and your own meshes. [docs/nodes.md](docs/nodes.md) explains each of them.
- **48 plants to start from**, as pictures in the library: trees, conifers, palms and other exotic plants, bushes, grasses, flowers and stylized ones. At High, trees have 10,000 to 22,000 triangles (three old ones up to 40,000), bushes about 2,000, and grasses a few hundred on cards.
- **Every age and season.** Two rows of buttons turn any plant into a sapling, a young, an old, a dying or a dead one, and into spring, summer, autumn or winter, with snow if you like. Each can be exported.
- **Limbs by hand.** Draw new limbs from the wood, bend them by their points, or choose many with a lasso and move, rotate, stretch, thicken or cut them together. A stamp puts hollows, burls, scars, mushrooms and broken stubs on the bark. A brush makes twigs and leaves denser, thinner, larger or smaller where you paint, colours them, and combs them. Twigs and leaves grow on it by themselves, and what was there stays.
- **Three styles for every plant**: smooth, faceted for a low-poly look, or made of blocks for voxel worlds. One switch turns the same oak from one into the other.
- **One model, five qualities.** Cinematic, High, Medium, Low and Billboard come from the same skeleton, so a plant keeps its shape. The oak has a million triangles for film and 16 as a billboard.
- **Cards by a switch.** Set a branch to *cards*, and the program draws its twigs into pictures and uses them instead of leaves. There is nothing to export and import again.
- **Wind** for the whole plant, each branch and each leaf, stored in the mesh in metres. [docs/wind.md](docs/wind.md) has the formula for your engine.
- **Bark and leaves from photos.** Ten barks and eight sets of leaves come with it, made from the free materials of [ambientCG](https://ambientcg.com) and [Poly Haven](https://polyhaven.com), or take pictures of your own. A tint gives them the colour you want, and exports bring them along.
- **Low-poly and stylized** plants from the same tools: faceted shading, leaf clouds, cones.
- **Export for your engine.** Choose [Godot](engines/godot/README.md) or [Unity](engines/unity/README.md), save into your project, and the plant is there with wind, light through its leaves and levels of detail. A script for [Unreal Engine](engines/unreal/README.md) is written but not tried yet.
- **Export** to glTF with all levels in one file, and to OBJ. It also works without a window, for build scripts.
- **The same plant everywhere.** A model and its seed give the same plant, to the last bit, on every system.

[docs/status.md](docs/status.md) says what is open.

## Run

Needs a stable Rust toolchain, and on Linux `pkg-config` and the development files of fontconfig (`libfontconfig1-dev` on Debian and Ubuntu). It is made for Linux, Windows and macOS; so far it has only run on macOS.

```sh
cargo run --release
cargo run --release -- --example Spruce
cargo run --release -- my-tree.astree --export tree.glb --levels   # no window
cargo run --release -- --example Oak --age 0.3 --season autumn --export young-oak.glb
cargo run --release -- --help
```

| In the viewport | Input |
|---|---|
| Turn, move, zoom | Drag, drag with Shift or another button, scroll |
| See the whole plant | Double-click |
| Draw and bend limbs | The tools at the left of the viewport, then as the line at the bottom says; [all of it](docs/nodes.md#branch) |

| In the hierarchy | Input |
|---|---|
| Add a generator to the selected one | Click it in the library under *Parts*, where groups fold |
| Add one anywhere | Double-click empty canvas, or drop a link there |
| Let a generator grow on another | Drag a link between them |

## Develop

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

[PROJECT.md](PROJECT.md) has the goals and the road ahead, [docs/architecture.md](docs/architecture.md) how it is built, [docs/decisions.md](docs/decisions.md) why. To work on Astra at the same time, point the dependency in `crates/astra-tree/Cargo.toml` at your checkout.

## Licence

MIT or Apache-2.0, at your choice. The textures are in the public domain (CC0), made from materials of [ambientCG](https://ambientcg.com); [their list](crates/tree-texture/files/README.md) says which. The bundled Inter font is under the [SIL Open Font License](assets/fonts/OFL-Inter.txt).

Astra Tree is not affiliated with SpeedTree or Unity. SpeedTree is a trademark of its owner.
