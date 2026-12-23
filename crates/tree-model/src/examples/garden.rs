//! More plants to start from: trees, bushes, grasses and flowers, as short recipes.
use crate::{Curve, GeneratorId, Kind, Model};

/// Adds a part from a recipe: settings with commas between them, such as
/// `angle 50 0.3, texture oak`. The second number is the variance. `length @ 0 1 1 0.3` is a
/// curve over the parent and `radius ~ 0 1 1 0.3` one along the part. `=Petals` starts from a
/// preset. Later settings win.
fn add(
    m: &mut Model,
    (kind, name, on): (Kind, &str, GeneratorId),
    recipes: &[&str],
) -> GeneratorId {
    let id = m
        .add(kind, name, on)
        .expect("recipes are put together correctly");
    let g = m.generator_mut(id).expect("just added");
    g.seed = id.0;
    for step in recipes.iter().flat_map(|r| r.split(',')) {
        let mut words = step.split_whitespace();
        let Some(key) = words.next() else { continue };
        if key.starts_with('=') {
            let name = step.trim().trim_start_matches('=');
            crate::presets::preset(name)
                .expect("recipes name presets that exist")
                .apply(g);
            continue;
        }
        let rest: Vec<&str> = words.collect();
        let numbers = |from: usize| -> Vec<f32> {
            rest[from..].iter().filter_map(|w| w.parse().ok()).collect()
        };
        match rest[0] {
            sign @ ("@" | "~") => {
                let points: Vec<[f32; 2]> = numbers(1).as_chunks::<2>().0.to_vec();
                g.change(key, |s| {
                    let curve = Curve::new(points);
                    if sign == "@" {
                        s.across = curve;
                    } else {
                        s.along = curve;
                    }
                });
            }
            word => match (word.parse::<f32>(), numbers(0).as_slice()) {
                (Ok(value), all) => {
                    g.set_number(key, value);
                    let variance = all.get(1).copied();
                    g.change(key, |s| s.variance = variance);
                }
                _ => g.set_choice(key, &rest.join(" ")),
            },
        }
    }
    id
}
fn start(name: &str, seed: u32, ambient: f32) -> (Model, GeneratorId) {
    let mut m = Model::new(name);
    m.seed = seed;
    let root = m.root();
    let g = m.generator_mut(root).expect("there is always a tree");
    g.set_number("ambient", ambient);
    (m, root)
}
fn spread(m: &mut Model, radius: f32) {
    let root = m.root();
    let g = m.generator_mut(root).expect("there is always a tree");
    g.set_number("ground", radius);
}

/// What differs between trees with broad leaves.
struct Broad<'a> {
    name: &'a str,
    seed: u32,
    /// For all bark.
    bark: &'a str,
    trunk: &'a str,
    boughs: &'a str,
    branches: &'a str,
    sprays: &'a str,
    shoots: &'a str,
    leaves: &'a str,
}
/// Sculpted wood, sprays that become cards in games, and single leaves for films.
fn broad(b: &Broad<'_>) -> (Model, GeneratorId, GeneratorId) {
    let (mut m, root) = start(b.name, b.seed, 0.8);
    let trunk = "length 8 0.03, radius 0.3, angle 0, gravity -0.3, gnarl 8, flare 0.3, flare_height 0.8, ridges 0.4, ridge_count 7, sides 20, body sculpted, reach 0.6, root_height 0.6, uneven 0.35, dirt 0.4, tint 0.5, tiling 2";
    let trunk = add(
        &mut m,
        (Kind::Branch, "Trunk", root),
        &[trunk, b.bark, b.trunk],
    );
    let boughs = "count 15, first 0.26, last 0.98, angle 64 0.12, angle @ 0 1 1 0.4, length 3.6 0.12, length @ 0 1 0.35 1 1 0.5, gravity -0.14 0.3, gnarl 18, bends 6, zigzag 7, radius 0, radius_share 0.5, flare 0.3, sides 7, detail 0.7, body sculpted, tint 0.5";
    let boughs = add(
        &mut m,
        (Kind::Branch, "Boughs", trunk),
        &[boughs, b.bark, b.boughs],
    );
    let branches = "mode interval, interval 0.42, first 0.22, angle 48 0.25, length 1.4 0.3, gravity -0.06 0.6, gnarl 20, zigzag 8, radius 0, radius_share 0.5, sides 4, detail 0.35, body sculpted, tint 0.5";
    let branches = add(
        &mut m,
        (Kind::Branch, "Branches", boughs),
        &[branches, b.bark, b.branches],
    );
    let sprays = "mode interval, interval 0.12, first 0.2, angle 52 0.3, length 0.75 0.25, gravity 0.03 0.5, gnarl 24, radius 0.009, sides 4, pictures 4, planes 1, card_fold 38, cards games, color #5d4a36";
    let sprays = add(
        &mut m,
        (Kind::Branch, "Sprays", branches),
        &[sprays, b.sprays],
    );
    let shoots = "mode interval, interval 0.09, first 0.12, angle 52 0.3, length 0.28 0.3, gnarl 20, radius 0.004, sides 3, color #5d4a36";
    let shoots = add(
        &mut m,
        (Kind::Branch, "Shoots", sprays),
        &[shoots, b.shoots],
    );
    let leaves = "mode interval, interval 0.045, first 0.15, angle 58 0.3, size 0.11 0.25, sky 0.5, droop 18 0.8, tint 0.8, tones 0.35, soft 0.55";
    add(&mut m, (Kind::Leaf, "Leaves", shoots), &[leaves, b.leaves]);
    (m, trunk, shoots)
}

pub fn red_maple() -> Model {
    broad(&Broad {
        name: "Red maple",
        seed: 6,
        bark: "texture weathered, color #5b4e45",
        trunk: "length 7.5, radius 0.27",
        boughs: "count 18, first 0.32, crown ball, length 3.2 0.08, gravity -0.24 0.15, gnarl 14",
        branches: "",
        sprays: "",
        shoots: "",
        leaves: "texture maple, outline maple, size 0.12 0.25, width 0.95, color #b3301f, autumn #c8341c, summer #55803a, tones 0.45",
    })
    .0
}
pub fn golden_ash() -> Model {
    broad(&Broad {
        name: "Golden ash",
        seed: 5,
        bark: "texture ridged, color #665c4e",
        trunk: "length 9.5, radius 0.27, gnarl 6",
        boughs: "count 17, first 0.3, crown dome, angle 52 0.12, length 3.3 0.12",
        branches: "",
        sprays: "",
        shoots: "",
        leaves: "texture long, outline lance, size 0.12 0.2, width 0.42, together 2, spiral 90, interval 0.05, color #d29a26, autumn #dba52c, summer #5b853b, tones 0.4",
    })
    .0
}
pub fn beech() -> Model {
    broad(&Broad {
        name: "Beech",
        seed: 4,
        bark: "texture smooth, color #6f6c64, tint 0.8, relief 0.4",
        trunk: "length 10, radius 0.38, first 0, ridges 0.5, reach 0.9",
        boughs: "count 19, first 0.2, crown dome, length 4 0.08, angle 64 0.1, gravity -0.2 0.2, gnarl 13",
        branches: "interval 0.46, length 1.6 0.3",
        sprays: "interval 0.165, length 0.92 0.25",
        shoots: "",
        leaves: "texture round, outline oval, size 0.095 0.2, width 0.7, color #47702c, autumn #b8692a",
    })
    .0
}
pub fn linden() -> Model {
    broad(&Broad {
        name: "Linden",
        seed: 4,
        bark: "texture furrowed, color #54493d, tint 0.75",
        trunk: "length 9, radius 0.33",
        boughs: "count 20, first 0.2, crown flame, length 3.4 0.1, angle 58 0.12",
        branches: "",
        sprays: "interval 0.13",
        shoots: "",
        leaves: "texture round, outline heart, size 0.12 0.2, width 0.9, color #5d8a38, autumn #d9b338",
    })
    .0
}
pub fn poplar() -> Model {
    broad(&Broad {
        name: "Poplar",
        seed: 3,
        bark: "texture furrowed, color #5f5748, tint 0.75",
        trunk: "length 13, radius 0.27, gnarl 4",
        boughs: "count 38, first 0.09, angle 24 0.2, angle @ 0 1 1 0.7, length 2.7 0.12, length @ 0 0.7 0.3 1 1 0.4, gravity -0.4 0.2, gnarl 9, radius_share 0.34, sides 5",
        branches: "interval 0.48, angle 28 0.3, length 0.8 0.3, gravity -0.3",
        sprays: "interval 0.17, angle 38 0.3, length 0.62 0.25",
        shoots: "",
        leaves: "texture round, outline drop, size 0.09 0.2, width 0.9, color #5f8c3b, autumn #e0b730",
    })
    .0
}
pub fn willow() -> Model {
    let (mut m, root) = start("Weeping willow", 6, 0.75);
    let bark = "texture furrowed, color #594d3c, tint 0.75, body sculpted";
    let trunk = add(
        &mut m,
        (Kind::Branch, "Trunk", root),
        &[
            bark,
            "length 5.4, radius 0.42, angle 5, gravity -0.3, gnarl 14, flare 0.3, flare_height 0.9, ridges 0.5, sides 22, reach 0.8, root_height 0.8, uneven 0.5, dirt 0.5, tiling 2",
        ],
    );
    let boughs = add(
        &mut m,
        (Kind::Branch, "Boughs", trunk),
        &[
            bark,
            "count 13, first 0.4, angle 58 0.15, angle @ 0 1 1 0.4, length 4.3 0.12, length @ 0 1 1 0.75, gravity -0.05 0.4, gnarl 16, bends 6, radius 0, radius_share 0.52, sides 7",
        ],
    );
    let branches = add(
        &mut m,
        (Kind::Branch, "Branches", boughs),
        &[
            bark,
            "mode interval, interval 0.42, first 0.25, angle 52 0.25, length 1.5 0.3, gravity 0.2 0.4, gnarl 16, radius 0, radius_share 0.45, sides 4, detail 0.35",
        ],
    );
    let whips = add(
        &mut m,
        (Kind::Branch, "Hanging whips", branches),
        &[
            "mode interval, interval 0.14, first 0.08, angle 78 0.2, length 2.8 0.35, gravity 0.93 0.05, gnarl 7, radius 0.006, sides 3, color #8a8a3e, cards games, pictures 4, planes 1, card_fold 30, detail 1.4, swing 0.25",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Leaves", whips),
        &[
            "mode interval, interval 0.026, first 0.02, angle 46 0.35, size 0.17 0.25, width 0.2, texture long, outline lance, sky 0.1, droop 20 0.6, tint 0.85, color #7d9c45, autumn #d8bd45, tones 0.35",
        ],
    );
    m
}
pub fn acacia() -> Model {
    let (mut m, root) = start("Acacia", 2, 0.6);
    let bark = "texture furrowed, color #6e5b48, tint 0.6, body sculpted";
    let trunk = add(
        &mut m,
        (Kind::Branch, "Trunk", root),
        &[
            bark,
            "length 3.6, radius 0.24, angle 9, gnarl 20, flare 0.3, ridges 0.35, sides 18, reach 0.5, root_height 0.4, tiling 2, radius ~ 0 1 1 0.72",
        ],
    );
    let boughs = add(
        &mut m,
        (Kind::Branch, "Boughs", trunk),
        &[
            bark,
            "count 12, first 0.76, angle 42 0.3, length 3.9 0.1, gravity 0.17 0.2, gnarl 9, bends 6, zigzag 8, radius 0, radius_share 0.58, sides 7",
        ],
    );
    let branches = add(
        &mut m,
        (Kind::Branch, "Branches", boughs),
        &[
            bark,
            "mode interval, interval 0.27, first 0.42, angle 56 0.2, length 1.4 0.2, gravity 0.02 0.5, gnarl 20, radius 0, radius_share 0.5, sides 4, detail 0.35",
        ],
    );
    let sprays = add(
        &mut m,
        (Kind::Branch, "Sprays", branches),
        &[
            "mode interval, interval 0.125, first 0.2, angle 55 0.3, length 0.7 0.25, gravity -0.35, gnarl 20, radius 0.007, sides 3, color #5d4a36, cards games, pictures 4, planes 1, card_fold 30",
        ],
    );
    let shoots = add(
        &mut m,
        (Kind::Branch, "Shoots", sprays),
        &[
            "mode interval, interval 0.07, first 0.1, angle 55 0.3, length 0.2 0.3, radius 0.003, sides 3, color #5d4a36",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Leaves", shoots),
        &[
            "mode interval, interval 0.022, together 2, spiral 20, angle 62 0.15, size 0.055 0.2, width 0.3, texture long, outline lance, sky 0.7, tint 0.85, color #6d8a3c, cycle evergreen, tones 0.35",
        ],
    );
    m
}
pub fn olive() -> Model {
    let mut b = broad(&Broad {
        name: "Olive",
        seed: 6,
        bark: "texture craggy, color #6d6455, relief 1.3",
        trunk: "length 3.3, radius 0.36, angle 8, gnarl 38, bends 5, ridges 0.8, ridge_count 6, winding 38, uneven 0.9, reach 0.5, sides 26, flare 0.4",
        boughs: "count 10, first 0.6, angle 50 0.2, length 2.1 0.15, gnarl 26, gravity -0.22 0.4",
        branches: "interval 0.3, length 1.1 0.3",
        sprays: "interval 0.11, length 0.6 0.25",
        shoots: "",
        leaves: "texture long, outline lance, size 0.075 0.2, width 0.24, together 2, spiral 90, interval 0.028, color #7f8f68, cycle evergreen, tones 0.4",
    });
    let shoots = b.2;
    add(
        &mut b.0,
        (Kind::Blob, "Olives", shoots),
        &[
            "count 1, first 0.3, knockout 0.82, size 0.028 0.2, height 1.3, rounds 1, lumps 0, color #4d5230, cycle fruit, upright 1",
        ],
    );
    b.0
}
pub fn apple() -> Model {
    let mut b = broad(&Broad {
        name: "Apple tree",
        seed: 1,
        bark: "texture scaly, color #5f5347",
        trunk: "length 3.4, radius 0.17, angle 4, gnarl 18, flare 0.25, reach 0.35, root_height 0.3, sides 16",
        boughs: "count 11, first 0.34, crown ball, angle 62 0.15, length 2.2 0.12, gnarl 24",
        branches: "interval 0.3, length 0.95 0.3",
        sprays: "interval 0.12, length 0.55 0.25, angle 55 0.3",
        shoots: "",
        leaves: "texture toothed, outline oval, size 0.085 0.2, width 0.6, color #54803a, autumn #d1a13a",
    });
    let (trunk, _) = (b.1, b.2);
    let of = |m: &Model, name: &str| m.generators().iter().find(|g| g.name == name).map(|g| g.id);
    let on = of(&b.0, "Branches").unwrap_or(trunk);
    add(
        &mut b.0,
        (Kind::Blob, "Apples", on),
        &[
            "mode interval, interval 0.42, first 0.3, spread 1, angle 110 0.2, size 0.085 0.15, height 0.92, sink 0, rounds 1, lumps 0.12, lump_size 1, color #b8281f, tones 0.35, cycle fruit, upright 1, soft 0",
        ],
    );
    b.0
}

/// What differs between conifers.
struct Conifer<'a> {
    name: &'a str,
    seed: u32,
    bark: &'a str,
    trunk: &'a str,
    boughs: &'a str,
    twigs: &'a str,
    needles: &'a str,
}
fn conifer(c: &Conifer<'_>) -> Model {
    let (mut m, root) = start(c.name, c.seed, 0.85);
    let trunk = "length 11 0.04, radius 0.2, angle 0, gnarl 3, flare 0.3, flare_height 0.5, ridges 0.25, sides 16, body sculpted, reach 0.4, root_height 0.35, tint 0.5, tiling 2";
    let trunk = add(
        &mut m,
        (Kind::Branch, "Trunk", root),
        &[trunk, c.bark, c.trunk],
    );
    let boughs = "mode interval, interval 0.4, together 5, spiral 31, first 0.05, last 0.985, angle 92 0.08, angle @ 0 1.06 1 0.4, length 2.7 0.13, length @ 0 1 1 0.07, gravity 0.03 0.6, gnarl 9, radius 0, radius_share 0.24, sides 3, detail 0.13, tint 0.5";
    let boughs = add(
        &mut m,
        (Kind::Branch, "Boughs", trunk),
        &[boughs, c.bark, c.boughs],
    );
    let twigs = "mode interval, interval 0.31, together 2, spiral 12, first 0.06, angle 54 0.12, length 0.28 0.2, length_share 0.28, length @ 0 0.75 0.3 1 1 0.35, gravity 0.14, gnarl 8, radius 0.005, sides 3, color #6d543c, cards games, pictures 4, planes 1, card_fold 24";
    let twigs = add(&mut m, (Kind::Branch, "Twigs", boughs), &[twigs, c.twigs]);
    let needles = "mode interval, interval 0.062, together 2, spiral 12, first 0, angle 47 0.2, size 0.22 0.2, size @ 0 0.85 0.3 1 1 0.6, width 0.36, texture spray, fold 12, droop 6 0.5, sky 0.35, stalk 0, tint 0.85, tones 0.3, soft 0.6, cycle evergreen";
    add(
        &mut m,
        (Kind::Leaf, "Needles", twigs),
        &[needles, c.needles],
    );
    m
}
pub fn blue_spruce() -> Model {
    conifer(&Conifer {
        name: "Blue spruce",
        seed: 2,
        bark: "texture scaly, color #6b5c52",
        trunk: "length 9.5",
        boughs: "length 2.6 0.1, interval 0.37",
        twigs: "",
        needles: "color #6f959a, tones 0.35",
    })
}
pub fn fir() -> Model {
    conifer(&Conifer {
        name: "Fir",
        seed: 5,
        bark: "texture scaly, color #6a5d50",
        trunk: "length 13, radius 0.23",
        boughs: "length 2.5 0.1, interval 0.44, gravity 0.12 0.5, first 0.07",
        twigs: "gravity 0.3",
        needles: "color #35563a",
    })
}
pub fn larch() -> Model {
    conifer(&Conifer {
        name: "Larch",
        seed: 3,
        bark: "texture pine, color #7a5f4d",
        trunk: "length 12.5, radius 0.2",
        boughs: "length 2.3 0.2, interval 0.42, together 4, first 0.16, gravity 0.16 0.6, gnarl 16",
        twigs: "interval 0.19, gravity 0.5 0.4",
        needles: "color #d9a032, summer #6f9a48, autumn #dca134, cycle leaf, size 0.17 0.2",
    })
}
pub fn cypress() -> Model {
    conifer(&Conifer {
        name: "Cypress",
        seed: 4,
        bark: "texture ridged, color #7a6a5a",
        trunk: "length 9, radius 0.17",
        boughs: "interval 0.24, together 5, first 0.03, angle 24 0.2, angle @ 0 1 1 0.6, length 1.3 0.12, length @ 0 0.75 0.3 1 0.8 0.7 1 0.35, gravity -0.5, radius_share 0.2",
        twigs: "interval 0.18, together 1, spiral 137, angle 32 0.25, length 0.23 0.2, length_share 0.28, gravity -0.4",
        needles: "color #35532f, sky 0, angle 26 0.3",
    })
}

pub fn banana() -> Model {
    let (mut m, root) = start("Banana plant", 3, 0.6);
    spread(&mut m, 0.35);
    let stems = add(
        &mut m,
        (Kind::Branch, "Stems", root),
        &[
            "count 3, angle 7 0.6, length 2 0.35, radius 0.11 0.25, gnarl 6, flare 0.35, flare_height 0.3, sides 12, texture smooth, tint 0.8, color #8c9a55, radius ~ 0 1 1 0.62",
        ],
    );
    let ribs = add(
        &mut m,
        (Kind::Branch, "Ribs", stems),
        &[
            "count 9, first 0.93, spread 0.5, angle 40 0.6, length 1.9 0.2, gravity 0.42 0.3, gnarl 5, radius 0.022, sides 4, color #a3b260",
        ],
    );
    add(
        &mut m,
        (Kind::Frond, "Leaves", ribs),
        &["=Banana leaf, width 0.6 0.12, across 4, color #5f9440, tones 0.3"],
    );
    m
}
pub fn fern() -> Model {
    let (mut m, root) = start("Fern", 2, 0.6);
    spread(&mut m, 0.05);
    let ribs = add(
        &mut m,
        (Kind::Branch, "Ribs", root),
        &[
            "count 34, cards games, planes 1, card_fold 12, pictures 4, angle 36 0.65, length 0.95 0.25, gravity 0.5 0.3, gnarl 7, radius 0.005, sides 3, color #7b7a3d",
        ],
    );
    let side = add(
        &mut m,
        (Kind::Branch, "Side ribs", ribs),
        &[
            "mode interval, interval 0.038, together 2, spiral 0, spread 0.05, first 0.12, angle 74 0.05, length 0.21 0.06, length @ 0 0.45 0.25 1 1 0.08, gravity 0.1, gnarl 2, radius 0.0012, sides 3, detail 0.1, color #7b8f42",
        ],
    );
    add(
        &mut m,
        (Kind::Frond, "Leaflets", side),
        &[
            "width 0.052 0.05, cuts 9, fold 8, across 1, color #5d8f3c, cycle straw, tones 0.25, width ~ 0 0.8 0.3 1 1 0.15",
        ],
    );
    add(
        &mut m,
        (Kind::Branch, "Young ones", root),
        &["=Fiddlehead, sides 4, count 4, color #86953f, length 0.4 0.25, radius 0.006"],
    );
    m
}
pub fn agave() -> Model {
    let (mut m, root) = start("Agave", 2, 0.7);
    spread(&mut m, 0.04);
    let ribs = add(
        &mut m,
        (Kind::Branch, "Ribs", root),
        &[
            "count 38, angle 44 0.75, length 0.75 0.15, gravity -0.12 0.5, gnarl 4, radius 0.012, sides 3, color #7f9a86",
        ],
    );
    add(
        &mut m,
        (Kind::Frond, "Leaves", ribs),
        &[
            "width 0.15 0.1, fold 34, across 2, color #7f9f8c, cycle evergreen, tones 0.2, flutter 0, width ~ 0 0.75 0.4 1 0.8 0.55 1 0.01",
        ],
    );
    m
}
pub fn cactus() -> Model {
    let (mut m, root) = start("Cactus", 3, 0.5);
    let skin = "ridges 0.32, ridge_count 14, color #5f8250, tones 0.1, gnarl 3, sides 56, flare 0";
    let body = add(
        &mut m,
        (Kind::Branch, "Body", root),
        &[
            skin,
            "length 3.6, radius 0.2, angle 0, radius ~ 0 0.85 0.4 1 0.9 0.9 0.97 0.6 1 0.12, detail 3, ridges ~ 0 1 1 1",
        ],
    );
    let arms = add(
        &mut m,
        (Kind::Branch, "Arms", body),
        &[
            skin,
            "count 4, first 0.35, last 0.62, angle 80 0.05, length 1.45 0.25, gravity -0.95, radius 0.125, sides 42, radius ~ 0 0.7 0.3 1 0.9 0.9 0.97 0.6 1 0.12, detail 4, bends 2",
        ],
    );
    for (on, name) in [(body, "Thorns"), (arms, "Thorns on arms")] {
        add(
            &mut m,
            (Kind::Leaf, name, on),
            &[
                "mode interval, interval 0.075, together 14, spiral 0, spread 0, first 0.02, angle 80 0.3, size 0.05 0.3, width 0.05, outline needle, sky 0, droop 0, fold 0, stalk 0, color #e2d6b0, cycle evergreen, flutter 0, soft 0",
            ],
        );
    }
    let blooms = add(
        &mut m,
        (Kind::Zone, "Blooms", arms),
        &["=Flower head, radius 0.02"],
    );
    add(
        &mut m,
        (Kind::Leaf, "Petals", blooms),
        &["=Petals, mode tip, count 14, size 0.075 0.15, width 0.5, angle 50 0.3, color #f3ecd4"],
    );
    m
}
pub fn bamboo() -> Model {
    let (mut m, root) = start("Bamboo", 4, 0.7);
    spread(&mut m, 0.55);
    let canes = add(
        &mut m,
        (Kind::Branch, "Canes", root),
        &[
            "count 18, angle 3.5 0.8, length 5.6 0.2, gravity 0.1 0.5, gnarl 4, radius 0.032 0.2, sides 8, color #8fa349, tones 0.3, radius ~ 0 1 0.7 0.75 1 0.12",
        ],
    );
    add(
        &mut m,
        (Kind::Blob, "Joints", canes),
        &[
            "mode interval, interval 0.38, first 0.03, last 0.75, spread 0, angle 90, form ball, size 0.074, height 0.3, sink 0.5, upright 1, lumps 0, rounds 0, color #7d9140, cycle evergreen, soft 0",
        ],
    );
    let twigs = add(
        &mut m,
        (Kind::Branch, "Twigs", canes),
        &[
            "mode interval, interval 0.2, first 0.32, angle 46 0.25, length 0.75 0.3, gravity 0.25 0.4, gnarl 12, radius 0.004, sides 3, color #9aa850, cards games, pictures 4, planes 1, card_fold 25",
        ],
    );
    let shoots = add(
        &mut m,
        (Kind::Branch, "Shoots", twigs),
        &[
            "mode interval, interval 0.1, first 0.15, angle 42 0.3, length 0.2 0.3, radius 0.002, sides 3, color #9aa850",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Leaves", shoots),
        &[
            "mode interval, interval 0.035, angle 40 0.4, size 0.16 0.25, width 0.14, texture long, outline lance, sky 0.35, droop 35 0.5, tint 0.85, color #7ba03f, cycle evergreen, tones 0.35",
        ],
    );
    m
}

/// A bush: stems from the ground, twigs and leaves.
fn bush(
    name: &str,
    seed: u32,
    stems: &str,
    twigs: &str,
    leaves: &str,
) -> (Model, GeneratorId, GeneratorId) {
    let (mut m, root) = start(name, seed, 0.85);
    spread(&mut m, 0.12);
    let base = "count 13, angle 36 0.7, length 1 0.2, radius 0.016 0.25, gravity -0.12 0.8, gnarl 24, sides 3, detail 0.3, texture smooth, tint 0.6, color #6d5b48";
    let stems = add(&mut m, (Kind::Branch, "Stems", root), &[base, stems]);
    let base = "mode interval, interval 0.07, first 0.18, angle 48 0.3, length 0.38 0.3, gnarl 22, radius 0.004, sides 3, color #6b5a40, cards games, pictures 5, planes 2";
    let twigs = add(&mut m, (Kind::Branch, "Twigs", stems), &[base, twigs]);
    let base = "mode interval, interval 0.034, together 2, spiral 90, first 0.12, angle 55 0.25, size 0.055 0.25, width 0.6, style card, sky 0.45, droop 12 0.6, tint 0.85, tones 0.35";
    add(&mut m, (Kind::Leaf, "Leaves", twigs), &[base, leaves]);
    (m, stems, twigs)
}
pub fn boxwood() -> Model {
    bush(
        "Boxwood",
        2,
        "count 38, angle 45 0.97, length 0.55 0.05, gravity -0.03, gnarl 7, radius 0.007, spread 0.1",
        "interval 0.074, length 0.26 0.15, first 0.35, angle 46 0.3",
        "texture round, outline oval, size 0.042 0.2, width 0.62, interval 0.026, color #48702f, cycle evergreen",
    )
    .0
}
pub fn hydrangea() -> Model {
    let (mut m, stems, _) = bush(
        "Hydrangea",
        3,
        "count 20, angle 29 0.9, length 0.82 0.1, gravity -0.05, gnarl 12, color #7a7a48",
        "interval 0.11, length 0.2 0.3, first 0.25",
        "texture toothed, outline drop, size 0.15 0.2, width 0.72, interval 0.06, color #56823c, autumn #a3683a",
    );
    let heads = add(
        &mut m,
        (Kind::Zone, "Flower heads", stems),
        &["=Flower head, radius 0.085 0.2, dome 1.1, angle 0"],
    );
    add(
        &mut m,
        (Kind::Leaf, "Flowers", heads),
        &[
            "mode count, count 24, first 0, last 1, angle 0, size 0.115 0.2, width 0.95, style card, texture blossom, sky 0, droop 0, fold 0, stalk 0, tint 0.9, color #8fa3dd, tones 0.4, cycle fruit",
        ],
    );
    m
}
pub fn rose_bush() -> Model {
    // In games the roses are in the pictures of the twigs, so there are many of those.
    let (mut m, _, twigs) = bush(
        "Rose bush",
        5,
        "count 17, angle 38 0.7, length 1 0.2, color #6b7440",
        "interval 0.08, length 0.36 0.3, pictures 9",
        "texture toothed, outline oval, size 0.055 0.2, width 0.68, color #3f6a33, autumn #a9672f",
    );
    let heads = add(
        &mut m,
        (Kind::Zone, "Roses", twigs),
        &["=Flower head, radius 0.008, angle 10, knockout 0.72"],
    );
    for (name, recipe) in [
        (
            "Outer petals",
            "count 7, size 0.05 0.12, angle 74 0.12, droop 30",
        ),
        (
            "Middle petals",
            "count 6, size 0.044 0.12, angle 44 0.15, droop -25",
        ),
        (
            "Inner petals",
            "count 5, size 0.036 0.1, angle 14 0.4, droop -45",
        ),
    ] {
        add(
            &mut m,
            (Kind::Leaf, name, heads),
            &[
                "=Petals, mode tip, outline heart, width 1.05, fold 8, color #c2263f, tones 0.25, cycle fruit, soft 0.2",
                recipe,
            ],
        );
    }
    m
}
pub fn berry_bush() -> Model {
    let (mut m, _, twigs) = bush(
        "Berry bush",
        4,
        "count 14, length 1.35 0.2, angle 34 0.7",
        "length 0.42 0.3",
        "texture round, outline oval, size 0.06 0.2, color #557d36, autumn #c9502a",
    );
    add(
        &mut m,
        (Kind::Blob, "Berries", twigs),
        &[
            "mode interval, interval 0.045, together 3, first 0.35, spread 1, knockout 0.68, angle 95 0.3, size 0.02 0.15, height 1, sink 0, rounds 1, lumps 0, color #c4231c, tones 0.25, cycle fruit, soft 0",
        ],
    );
    m
}
pub fn juniper() -> Model {
    bush(
        "Juniper",
        2,
        "count 20, angle 68 0.4, length 1.25 0.2, gravity -0.06 0.6, gnarl 14, radius 0.014",
        "interval 0.105, length 0.46 0.25, angle 42 0.25, planes 1, card_fold 28",
        "texture spray, outline needle, size 0.13 0.2, width 0.42, interval 0.045, angle 34 0.3, sky 0.2, color #4f7560, cycle evergreen",
    )
    .0
}
pub fn lavender() -> Model {
    let (mut m, root) = start("Lavender", 3, 0.6);
    spread(&mut m, 0.12);
    let low = add(
        &mut m,
        (Kind::Branch, "Shoots", root),
        &[
            "count 75, cards games, planes 2, pictures 4, angle 42 0.8, length 0.24 0.25, gravity -0.1, gnarl 8, radius 0.0018, sides 3, color #7f8c66",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Leaves", low),
        &[
            "mode interval, interval 0.02, together 2, spiral 90, angle 34 0.3, size 0.05 0.2, width 0.12, outline needle, style folded, sky 0.2, color #8a9a78, cycle evergreen, tones 0.3",
        ],
    );
    let stalks = add(
        &mut m,
        (Kind::Branch, "Stalks", root),
        &[
            "count 70, cards games, planes 2, pictures 5, angle 26 0.8, length 0.52 0.15, gravity 0.05 0.8, gnarl 6, radius 0.0015, sides 3, color #7c8a5c",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Flowers", stalks),
        &[
            "mode interval, interval 0.0125, together 5, spiral 36, first 0.72, angle 42 0.3, size 0.017 0.25, size @ 0 1 0.8 0.9 1 0.55, width 0.55, outline drop, style folded, sky 0, droop 0, color #7a5cc0, tones 0.45, cycle fruit, soft 0.2",
        ],
    );
    m
}

/// Tufts of blades. In games each is a picture on two cards, and only films have the blades.
fn tufts(m: &mut Model, name: &str, tuft: &str, stalks: &str, blade: &str) {
    let root = m.root();
    let base = "count 34, angle 7 0.8, length 0.4 0.2, radius 0.0012, sides 3, color #71863c, cards games, pictures 5, planes 2, swing 0.2";
    let tuft = add(m, (Kind::Branch, name, root), &[base, tuft]);
    let base = "count 9, first 0, last 0.03, angle 24 0.7, length 0.42 0.35, gravity 0.35 0.5, gnarl 8, radius 0.002, sides 3, color #71863c";
    let stalks = add(m, (Kind::Branch, "Stalks", tuft), &[base, stalks]);
    add(
        m,
        (Kind::Frond, "Blades", stalks),
        &["=Blade, width 0.012 0.25, color #76983f, tones 0.35", blade],
    );
}
pub fn grass() -> Model {
    let (mut m, _) = start("Grass", 2, 0.5);
    spread(&mut m, 0.26);
    tufts(&mut m, "Tufts", "", "", "");
    m
}

/// Stalks with a blade on each.
fn blades(m: &mut Model, name: &str, stalks: &str, blade: &str) -> GeneratorId {
    let root = m.root();
    let base = "count 90, angle 24 0.7, length 0.6 0.35, gravity 0.35 0.5, gnarl 8, radius 0.002, sides 3, color #71863c";
    let stalks = add(m, (Kind::Branch, name, root), &[base, stalks]);
    add(
        m,
        (Kind::Frond, "Blades", stalks),
        &["=Blade, color #76983f, tones 0.35", blade],
    );
    stalks
}
pub fn meadow() -> Model {
    let (mut m, root) = start("Meadow grass", 2, 0.5);
    spread(&mut m, 0.3);
    tufts(&mut m, "Low grass", "count 40", "", "");
    let tall = add(
        &mut m,
        (Kind::Branch, "Stalks", root),
        &[
            "count 26, cards games, planes 2, pictures 4, angle 10 0.8, length 0.85 0.2, gravity 0.16 0.6, gnarl 6, radius 0.0016, sides 3, color #9c9a55",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Seeds", tall),
        &[
            "mode interval, interval 0.012, together 3, first 0.76, angle 24 0.4, size 0.024 0.25, width 0.28, outline lance, style folded, sky 0, droop 0, color #b59f62, tones 0.35, cycle straw",
        ],
    );
    m
}
pub fn wheat() -> Model {
    let (mut m, _) = start("Wheat", 3, 0.5);
    spread(&mut m, 0.22);
    let stalks = blades(
        &mut m,
        "Stalks",
        "count 46, cards games, planes 2, pictures 5, angle 6 0.8, length 0.92 0.1, gravity 0.1 0.6, gnarl 4, radius 0.0022, color #cfa953",
        "width 0.004, color #cfa953, cycle evergreen",
    );
    let low = blades(
        &mut m,
        "Leaves",
        "count 60, cards games, planes 1, pictures 4, angle 20 0.7, length 0.55 0.3, gravity 0.5 0.4, color #c3a452",
        "width 0.011, color #c6a550, cycle evergreen",
    );
    let _ = low;
    add(
        &mut m,
        (Kind::Leaf, "Grains", stalks),
        &[
            "mode interval, interval 0.0085, together 2, spiral 90, first 0.9, spread 0, angle 24 0.15, size 0.019 0.1, width 0.5, outline drop, style folded, sky 0, droop 0, color #dcb65c, tones 0.25, cycle evergreen",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Beards", stalks),
        &[
            "mode interval, interval 0.012, together 2, spiral 90, first 0.9, angle 15 0.3, size 0.085 0.2, width 0.02, outline needle, style folded, sky 0, droop 0, fold 0, color #e3c67a, cycle evergreen",
        ],
    );
    m
}
pub fn reeds() -> Model {
    let (mut m, root) = start("Reeds", 2, 0.5);
    spread(&mut m, 0.35);
    tufts(
        &mut m,
        "Tufts",
        "count 20, angle 5 0.8, length 1.5 0.2",
        "count 6, last 0.02, angle 6 0.8, length 1.6 0.25, gravity 0.14 0.7, gnarl 4, radius 0.004",
        "width 0.022 0.2, color #6d8f43",
    );
    let stalks = add(
        &mut m,
        (Kind::Branch, "Stalks", root),
        &[
            "count 13, cards games, planes 2, pictures 4, angle 5 0.8, length 1.75 0.15, gnarl 3, radius 0.006, sides 6, color #8a9450, radius ~ 0 1 1 0.5",
        ],
    );
    add(
        &mut m,
        (Kind::Blob, "Cattails", stalks),
        &[
            "mode count, count 1, first 0.9, last 0.9, spread 0, angle 0, form ball, size 0.036, height 5.5, sink 0.5, stalk 0, upright 0.2, lumps 0.05, rounds 2, color #6b4024, tones 0.2, cycle evergreen, soft 0",
        ],
    );
    m
}
pub fn feather_grass() -> Model {
    let (mut m, root) = start("Pampas grass", 4, 0.5);
    spread(&mut m, 0.2);
    tufts(
        &mut m,
        "Tufts",
        "count 44, angle 34 0.7, length 0.9 0.25, gravity 0.3",
        "count 8, last 0.05, angle 16 0.8, length 1.2 0.25, gravity 0.6 0.4, gnarl 5",
        "width 0.011 0.2, color #87994f",
    );
    let stalks = add(
        &mut m,
        (Kind::Branch, "Stalks", root),
        &[
            "count 14, cards games, planes 2, pictures 4, angle 12 0.7, length 2.1 0.15, gravity 0.08 0.6, gnarl 4, radius 0.005, sides 4, color #c5b27c",
        ],
    );
    let plumes = add(
        &mut m,
        (Kind::Branch, "Plumes", stalks),
        &[
            "mode interval, interval 0.022, together 3, first 0.7, angle 20 0.35, length 0.26 0.25, length @ 0 0.7 0.35 1 1 0.4, gravity 0.4 0.5, radius 0.001, sides 3, detail 0.3, color #e0d2ae",
        ],
    );
    add(
        &mut m,
        (Kind::Frond, "Hairs", plumes),
        &[
            "width 0.042 0.2, cuts 3, fold 0, across 1, color #eadfc2, tones 0.2, cycle evergreen, width ~ 0 0.5 0.4 1 1 0.2",
        ],
    );
    m
}

/// Stalks with a flower on each, over a rosette of leaves.
fn flowers(
    name: &str,
    seed: u32,
    radius: f32,
    stalks: &str,
    head: &str,
) -> (Model, GeneratorId, GeneratorId) {
    let (mut m, root) = start(name, seed, 0.4);
    spread(&mut m, radius);
    let base = "count 9, angle 14 0.7, length 0.4 0.2, gravity 0.05 0.9, gnarl 9, radius 0.0024, sides 4, color #6d8b3f";
    let stalks = add(&mut m, (Kind::Branch, "Stalks", root), &[base, stalks]);
    let heads = add(
        &mut m,
        (Kind::Zone, "Flowers", stalks),
        &["=Flower head, radius 0.01, angle 18 0.8", head],
    );
    (m, stalks, heads)
}
fn heart(m: &mut Model, on: GeneratorId, recipe: &str) {
    add(
        m,
        (Kind::Blob, "Hearts", on),
        &[
            "mode count, count 1, first 0, last 0, spread 0, angle 0, form ball, size 0.022, height 0.55, sink 0.4, upright 0, rounds 0, lumps 0.1, color #e3b322, cycle fruit, soft 0",
            recipe,
        ],
    );
}
pub fn daisy() -> Model {
    let (mut m, _, heads) = flowers(
        "Daisies",
        3,
        0.17,
        "count 15, length 0.34 0.25",
        "radius 0.008",
    );
    add(
        &mut m,
        (Kind::Leaf, "Petals", heads),
        &[
            "=Petals, style folded, mode tip, count 21, outline oval, size 0.032 0.08, width 0.27, angle 82 0.06, droop 8 0.5, fold 8, color #f4f3ee, tones 0.08, cycle fruit",
        ],
    );
    heart(&mut m, heads, "size 0.024");
    let root = m.root();
    add(
        &mut m,
        (Kind::Branch, "Rosettes", root),
        &[
            "count 60, cards games, planes 1, pictures 4, angle 58 0.45, length 0.11 0.3, gravity -0.1, radius 0.0015, sides 3, color #5d7f38",
        ],
    );
    let rosette = m.generators().last().map(|g| g.id).unwrap_or(root);
    add(
        &mut m,
        (Kind::Leaf, "Leaves", rosette),
        &[
            "mode tip, count 1, angle 8 0.5, outline drop, size 0.075 0.25, width 0.42, sky 0.6, droop 25, color #567f35, cycle evergreen, tones 0.35",
        ],
    );
    m
}
pub fn poppy() -> Model {
    let (mut m, stalks, heads) = flowers(
        "Poppies",
        2,
        0.18,
        "count 10, length 0.55 0.25, gnarl 14",
        "radius 0.006, angle 24 0.8",
    );
    add(
        &mut m,
        (Kind::Leaf, "Petals", heads),
        &[
            "=Petals, mode tip, count 4, outline heart, size 0.062 0.1, width 1.35, angle 58 0.14, droop -38 0.3, fold 0, color #d3261a, tones 0.22, cycle fruit",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Inner petals", heads),
        &[
            "=Petals, mode tip, count 3, spiral 60, outline heart, size 0.05 0.1, width 1.3, angle 36 0.2, droop -40, fold 0, color #c21f16, tones 0.2, cycle fruit",
        ],
    );
    heart(&mut m, heads, "size 0.017, height 0.9, color #26251f");
    add(
        &mut m,
        (Kind::Leaf, "Leaves", stalks),
        &[
            "mode interval, interval 0.05, first 0.02, last 0.5, angle 48 0.3, outline oak, size 0.12 0.3, width 0.4, sky 0.4, droop 40 0.4, color #5f8443, tones 0.3, cycle straw",
        ],
    );
    m
}
pub fn tulip() -> Model {
    let (mut m, _, heads) = flowers(
        "Tulips",
        2,
        0.16,
        "count 9, length 0.4 0.12, angle 7 0.8, gnarl 5, radius 0.0042",
        "radius 0.007, angle 5 0.8",
    );
    add(
        &mut m,
        (Kind::Leaf, "Outer petals", heads),
        &[
            "=Petals, mode tip, count 5, outline oval, size 0.078 0.05, width 0.66, angle 27 0.05, droop -44, fold 6, color #dd3a4c, tones 0.25, cycle blossom",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Inner petals", heads),
        &[
            "=Petals, mode tip, count 4, outline oval, size 0.074 0.05, width 0.66, angle 20 0.05, droop -34, fold 6, color #e8566a, tones 0.2, cycle blossom",
        ],
    );
    let root = m.root();
    let ribs = add(
        &mut m,
        (Kind::Branch, "Leaf ribs", root),
        &[
            "count 26, angle 24 0.6, length 0.33 0.2, gravity 0.18 0.7, gnarl 5, radius 0.002, sides 3, color #6f9160",
        ],
    );
    add(
        &mut m,
        (Kind::Frond, "Leaves", ribs),
        &[
            "width 0.052 0.2, fold 34, across 2, color #6b935f, tones 0.25, cycle straw, width ~ 0 0.7 0.35 1 1 0.02",
        ],
    );
    m
}
pub fn cornflower() -> Model {
    let (mut m, stalks, heads) = flowers(
        "Cornflowers",
        4,
        0.16,
        "count 14, length 0.5 0.25, angle 14 0.7",
        "radius 0.007",
    );
    add(
        &mut m,
        (Kind::Leaf, "Petals", heads),
        &[
            "=Petals, style folded, mode tip, count 11, outline maple, size 0.036 0.15, width 0.62, angle 60 0.12, droop 10, color #3f5fd0, tones 0.3, cycle fruit",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Inner petals", heads),
        &[
            "=Petals, style folded, mode tip, count 14, outline lance, size 0.02 0.2, width 0.2, angle 26 0.4, droop 0, color #6a45b5, tones 0.3, cycle fruit",
        ],
    );
    heart(
        &mut m,
        heads,
        "size 0.016, height 1.1, sink 0.85, color #55692f",
    );
    add(
        &mut m,
        (Kind::Leaf, "Leaves", stalks),
        &[
            "mode interval, interval 0.035, first 0.03, last 0.8, angle 34 0.3, style folded, outline lance, size 0.1 0.3, width 0.1, sky 0.2, droop 24 0.5, color #7d9468, tones 0.25, cycle straw",
        ],
    );
    m
}
pub fn foxglove() -> Model {
    let (mut m, root) = start("Foxglove", 3, 0.5);
    spread(&mut m, 0.12);
    let stalks = add(
        &mut m,
        (Kind::Branch, "Stalks", root),
        &["count 5, angle 7 0.7, length 1.15 0.18, gnarl 5, radius 0.007, sides 6, color #74904a"],
    );
    add(
        &mut m,
        (Kind::Blob, "Bells", stalks),
        &[
            "mode interval, interval 0.044, together 2, spiral 70, first 0.42, last 0.96, angle 112 0.08, size 0.041 0.08, size @ 0 1 0.7 0.8 1 0.3, form drop, height 1.7, sink 0, upright 0, rounds 0, lumps 0, color #8f3f86, tones 0.3, cycle fruit, soft 0.2",
        ],
    );
    add(
        &mut m,
        (Kind::Leaf, "Leaves", stalks),
        &[
            "mode interval, interval 0.035, first 0, last 0.36, angle 62 0.2, size 0.26 0.2, size @ 0 1 1 0.4, texture toothed, outline drop, style folded, width 0.42, sky 0.5, droop 35, tint 0.85, color #5c8544, cycle straw",
        ],
    );
    m
}

pub fn birch() -> Model {
    broad(&Broad {
        name: "Birch",
        seed: 4,
        bark: "texture patchy, color #cfcabd, tint 0.4, relief 0.5",
        trunk: "length 12, radius 0.17, gnarl 7, ridges 0.2, reach 0.25, root_height 0.3, sides 16, flare 0.35, tiling 1",
        boughs: "count 24, first 0.2, angle 44 0.15, angle @ 0 1.1 1 0.6, length 2.6 0.15, length @ 0 0.8 0.25 1 1 0.25, gravity 0 0.8, gnarl 14, radius_share 0.34, sides 5, color #7d7267, texture smooth, tint 0.9",
        branches: "interval 0.38, length 1 0.3, gravity 0.3 0.4, color #5b4a40, texture smooth, tint 0.9",
        sprays: "interval 0.12, length 0.75 0.3, gravity 0.75 0.2, color #5b4336",
        shoots: "gravity 0.4, length 0.2 0.3",
        leaves: "texture toothed, outline drop, size 0.07 0.2, width 0.7, sky 0.25, droop 30 0.6, color #7fa345, autumn #dcae35",
    })
    .0
}
pub fn spruce() -> Model {
    conifer(&Conifer {
        name: "Spruce",
        seed: 3,
        bark: "texture scaly, color #6b5243",
        trunk: "length 12.5, radius 0.22",
        boughs: "length 2.7 0.12, interval 0.45, gravity 0.1 0.6",
        twigs: "gravity 0.45 0.3",
        needles: "color #3f6239",
    })
}
pub fn shrub() -> Model {
    bush(
        "Shrub",
        3,
        "count 20, angle 36 0.85, length 1.2 0.15, gravity -0.12 0.5, gnarl 16",
        "interval 0.11, length 0.5 0.2, first 0.22",
        "texture round, outline oval, size 0.06 0.2, color #6a9440, autumn #cf8d2e",
    )
    .0
}
