//! The crates only know the ones below them, so that the core works without the window, in a
//! game engine or on a server. `docs/architecture.md` has the picture.
use std::path::Path;

/// Each crate, with everything of ours that it may use.
const LAYERS: [(&str, &[&str]); 6] = [
    ("tree-texture", &[]),
    ("tree-model", &["tree-texture"]),
    ("tree-grow", &["tree-model"]),
    ("tree-mesh", &["tree-texture", "tree-model", "tree-grow"]),
    (
        "tree-export",
        &["tree-texture", "tree-model", "tree-grow", "tree-mesh"],
    ),
    (
        "astra-tree",
        &[
            "tree-texture",
            "tree-model",
            "tree-grow",
            "tree-mesh",
            "tree-export",
        ],
    ),
];

#[test]
fn crates_only_use_the_ones_below() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let count = std::fs::read_dir(&crates).unwrap().flatten();
    let count = count
        .filter(|f| f.path().join("Cargo.toml").exists())
        .count();
    assert_eq!(count, LAYERS.len(), "a crate is missing from the table");
    for (name, may) in LAYERS {
        let manifest = std::fs::read_to_string(crates.join(name).join("Cargo.toml")).unwrap();
        let uses = manifest.lines().filter_map(|line| {
            let key = line.split(['=', '.', ' ']).next()?;
            (key.starts_with("tree-") || key == "astra" || key == "wgpu").then_some(key)
        });
        for used in uses {
            let window = name == "astra-tree" && used == "astra";
            assert!(window || may.contains(&used), "{name} must not use {used}");
        }
    }
}
