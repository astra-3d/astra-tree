# Astra Tree

An editor for trees and plants, built with the [Astra](https://github.com/astra-3d/astra-gui) GUI framework. Sister of Astra Terrain, and looks like it.

## Rules that are easy to break

- **Clean room.** SpeedTree is known only from its public documentation. modular_tree, Easy-Tree, tree-gen, arbrume and arbaro are GPL: never read, copy or translate their code, presets or assets.
- **Layers.** `tree-texture`, `tree-model` < `tree-grow` < `tree-mesh` < `tree-export` < `astra-tree`. Only the last one knows Astra or the GPU; a test checks it.
- **Same plant everywhere.** The core uses `libm` and glam's `scalar-math`, never `f32::sin` and the like, no hash maps that are walked through, no threads that change an order. The fingerprints in `tree-grow` change only on purpose, with a line in `docs/decisions.md`.
- **Random numbers are looked up** by part and property (`chance.rs`), never drawn in a row, so one edit leaves the rest alone.
- **Every setting changes the plant.** Tests check it. A new one goes into the table in `properties.rs`; then run `UPDATE_DOCS=1 cargo test -p tree-model --test settings`.
- **Textures** are CC0 only, with their source in `crates/tree-texture/files/README.md`, and made by `tools/prepare_textures.py`. They are divided by their mean colour, which `level` brings back.
- **Thin triangles face the way of their normals** (`shade::face`), or leaves are dark in other programs.
- **Saved models.** Settings are read by key; renaming a key or a choice breaks files.
- **Public API only.** If something is hard to express with Astra, fix it in Astra.
- **Decisions** go into `docs/decisions.md`. Performance numbers are targets until `cargo run --release -p tree-mesh --example timing` or something else measured them.

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` must pass before a commit. `--screenshot out.png` shows what a change looks like.
