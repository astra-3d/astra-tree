//! Plants to start from. Each is made of the same few generators, with other settings.

use crate::{Curve, GeneratorId, Kind, Model};

/// A plant to start from.
pub struct Example {
    /// Its name.
    pub name: &'static str,
    /// What it shows.
    pub about: &'static str,
    /// Makes it.
    pub model: fn() -> Model,
}

/// All examples.
pub const EXAMPLES: [Example; 15] = [
    Example {
        name: "Oak",
        about: "An old tree, sculpted with its roots, knots and moss. Every leaf at Cinematic, 30,000 triangles for games at High.",
        model: oak,
    },
    Example {
        name: "Birch",
        about: "A slender trunk with hanging twigs.",
        model: birch,
    },
    Example {
        name: "Spruce",
        about: "Whorls of boughs that become shorter towards the top.",
        model: spruce,
    },
    Example {
        name: "Shrub",
        about: "Many stems from one place.",
        model: shrub,
    },
    Example {
        name: "Palm",
        about: "Fronds with many leaflets on a ringed trunk.",
        model: palm,
    },
    Example {
        name: "Grass",
        about: "A clump of single blades.",
        model: grass,
    },
    Example {
        name: "Ivy trunk",
        about: "A broken trunk with vines that carry leaves.",
        model: ivy,
    },
    Example {
        name: "Low-poly tree",
        about: "Forks with faceted leaf clouds.",
        model: low_poly,
    },
    Example {
        name: "Chunky tree",
        about: "A stout trunk with one crown in large faces, light above and dark below.",
        model: chunky,
    },
    Example {
        name: "Block oak",
        about: "An old mossy tree of cubes with plates of leaves. Any plant can be made of them.",
        model: block_oak,
    },
    Example {
        name: "Toy pine",
        about: "A stylized conifer made of cones.",
        model: toy_pine,
    },
    Example {
        name: "Game maple",
        about: "Every twig is a card, ready for a game.",
        model: game_maple,
    },
    Example {
        name: "Old stump",
        about: "Torn wood, moss, mushrooms and a hollow, among fallen leaves.",
        model: stump,
    },
    Example {
        name: "Sunflower",
        about: "Petals and seeds on a zone, which side stems repeat.",
        model: sunflower,
    },
    Example {
        name: "Sakura",
        about: "An old cherry in blossom, leaning and twisted, for games at High.",
        model: sakura,
    },
];

/// A generator from a preset, with other settings where they differ.
fn from_preset(
    model: &mut Model,
    (preset, name, parent): (&str, &str, GeneratorId),
    numbers: Numbers<'_>,
    choices: &[(&str, &str)],
) -> GeneratorId {
    let preset = crate::presets::preset(preset).expect("examples name presets that exist");
    let id = model
        .add(preset.kind, name, parent)
        .expect("examples are put together correctly");
    let g = model.generator_mut(id).expect("just added");
    preset.apply(g);
    for &(key, name) in choices {
        g.set_choice(key, name);
    }
    for &(key, value, variance) in numbers {
        g.set_number(key, value);
        g.change(key, |s| s.variance = Some(variance));
    }
    id
}

fn palm() -> Model {
    let mut m = Model::new("Palm");
    let root = m.root();
    let trunk = from_preset(
        &mut m,
        ("Trunk", "Trunk", root),
        &[
            ("length", 7.5, 0.),
            ("angle", 9., 0.),
            ("radius", 0.17, 0.),
            ("gravity", -0.12, 0.),
            ("gnarl", 10., 0.),
            ("flare", 0.6, 0.),
        ],
        &[("color", "#8b7358")],
    );
    let g = m.generator_mut(trunk).expect("just added");
    g.change("radius", |s| {
        s.along = Curve::new([[0., 1.], [0.3, 0.8], [1., 0.62]])
    });
    let ribs = from_preset(
        &mut m,
        ("Stalks", "Ribs", trunk),
        &[
            ("count", 26., 0.),
            ("first", 0.965, 0.),
            ("angle", 62., 0.55),
            ("length", 2.9, 0.12),
            ("gravity", 0.42, 0.25),
            ("gnarl", 5., 0.),
            ("radius", 0.022, 0.),
            ("sides", 4., 0.),
        ],
        &[("color", "#7d8a45")],
    );
    from_preset(&mut m, ("Palm frond", "Fronds", ribs), &[], &[]);
    photo(&mut m, trunk, "ridged", 0.6, Some(1.));
    m
}

fn stump() -> Model {
    let mut m = Model::new("Old stump");
    let root = m.root();
    let trunk = from_preset(
        &mut m,
        ("Trunk", "Stump", root),
        &[
            ("length", 3.4, 0.),
            ("radius", 0.42, 0.),
            ("angle", 5., 0.),
            ("gnarl", 14., 0.),
            ("ridges", 0.35, 0.),
            ("flare", 0.8, 0.),
            ("broken", 1., 0.),
            ("broken_at", 0.5, 0.),
            ("sides", 32., 0.),
        ],
        &[("color", "#6f5a47")],
    );
    let roots = from_preset(
        &mut m,
        ("Roots", "Roots", trunk),
        &[],
        &[("color", "#6f5a47")],
    );
    from_preset(&mut m, ("Hollow end", "Rotten top", trunk), &[], &[]);
    let hollow = from_preset(
        &mut m,
        ("Tree hollow", "Hollow", trunk),
        &[("size_share", 0.7, 0.)],
        &[],
    );
    // On a side without moss.
    m.generator_mut(hollow).expect("just added").seed = 7;
    from_preset(
        &mut m,
        ("Branch scars", "Scars", trunk),
        &[("count", 3., 0.)],
        &[],
    );
    from_preset(
        &mut m,
        ("Shelf mushrooms", "Mushrooms", trunk),
        &[("last", 0.8, 0.)],
        &[],
    );
    let boughs = from_preset(
        &mut m,
        ("Boughs", "Dead boughs", trunk),
        &[
            ("count", 3., 0.),
            ("first", 0.5, 0.),
            ("length", 1., 0.4),
            ("broken", 1., 0.),
            ("radius_share", 0.25, 0.),
        ],
        &[("color", "#6f5a47")],
    );
    from_preset(&mut m, ("Torn end", "Torn ends", boughs), &[], &[]);
    from_preset(
        &mut m,
        ("Moss", "Moss on boughs", boughs),
        &[],
        &[("side", "above")],
    );
    from_preset(&mut m, ("Moss", "Moss", trunk), &[("end", 0.8, 0.)], &[]);
    let area = from_preset(
        &mut m,
        ("Scatter area", "Around it", root),
        &[("radius", 1.7, 0.)],
        &[],
    );
    let leaves = from_preset(
        &mut m,
        ("Fallen leaves", "Fallen leaves", area),
        &[("size", 0.1, 0.3), ("tones", 0.6, 0.)],
        &[("outline", "oak"), ("color", "#a5672f")],
    );
    photo(&mut m, trunk, "furrowed", 0.5, Some(2.));
    photo(&mut m, roots, "furrowed", 0.5, Some(1.));
    photo(&mut m, boughs, "furrowed", 0.5, Some(1.));
    photo(&mut m, leaves, "dry oak", 0.2, None);
    m
}

fn sunflower() -> Model {
    let mut m = Model::new("Sunflower");
    let root = m.root();
    let stem = from_preset(
        &mut m,
        ("Trunk", "Stem", root),
        &[
            ("length", 1.7, 0.),
            ("radius", 0.022, 0.),
            ("flare", 0.2, 0.),
            ("gnarl", 12., 0.),
            ("gravity", -0.15, 0.),
            ("sides", 10., 0.),
        ],
        &[("color", "#6d8b3f")],
    );
    let g = m.generator_mut(stem).expect("just added");
    // It stays thick up to the flower.
    g.change("radius", |s| s.along = Curve::new([[0., 1.], [1., 0.6]]));
    from_preset(
        &mut m,
        ("Leaves", "Leaves", stem),
        &[
            ("interval", 0.17, 0.),
            ("first", 0.15, 0.),
            ("last", 0.85, 0.),
            ("size", 0.26, 0.2),
            ("width", 0.75, 0.),
            ("angle", 70., 0.1),
            ("droop", 50., 0.2),
        ],
        &[("outline", "heart"), ("color", "#5d8a3a")],
    );
    let head = from_preset(
        &mut m,
        ("Flower head", "Flower head", stem),
        &[("radius", 0.09, 0.), ("angle", 55., 0.)],
        &[],
    );
    from_preset(
        &mut m,
        ("Petals", "Petals", head),
        &[
            ("count", 34., 0.),
            ("size", 0.13, 0.15),
            ("width", 0.32, 0.),
            ("angle", 62., 0.2),
            ("droop", 15., 0.),
        ],
        &[("mode", "tip"), ("color", "#f0b81e")],
    );
    from_preset(
        &mut m,
        ("Fruit", "Seeds", head),
        &[
            ("knockout", 0., 0.),
            ("count", 320., 0.),
            ("first", 0., 0.),
            ("last", 1., 0.),
            ("size", 0.011, 0.),
            ("angle", 0., 0.),
            ("spread", 0., 0.),
            ("rounds", 0., 0.),
            ("upright", 0., 0.),
        ],
        &[("mode", "count"), ("color", "#4a2f1a")],
    );
    from_preset(
        &mut m,
        ("Fruit", "Heart", head),
        &[
            ("knockout", 0., 0.),
            ("count", 1., 0.),
            ("first", 0., 0.),
            ("last", 0., 0.),
            ("size", 0.18, 0.),
            ("height", 0.3, 0.),
            ("sink", 0.72, 0.),
            ("angle", 0., 0.),
            ("upright", 0., 0.),
        ],
        &[("mode", "count"), ("form", "ball"), ("color", "#6b5a2a")],
    );
    let sides = from_preset(
        &mut m,
        ("Boughs", "Side stems", stem),
        &[
            ("count", 3., 0.),
            ("first", 0.5, 0.),
            ("last", 0.85, 0.),
            ("length", 0.4, 0.2),
            ("angle", 45., 0.1),
            ("gravity", -0.4, 0.),
            ("radius_share", 0.55, 0.),
        ],
        &[("color", "#6d8b3f")],
    );
    // Below the parts of the first flower.
    m.generator_mut(sides).expect("just added").at[1] += 220.;
    let again = from_preset(&mut m, ("Reference", "Flowers", sides), &[], &[]);
    m.refer(again, Some(head))
        .expect("a flower grows on any stem");
    m
}

fn grass() -> Model {
    let mut m = Model::new("Grass");
    let root = m.root();
    m.generator_mut(root)
        .expect("every model has one")
        .set_number("ground", 0.22);
    let stalks = from_preset(
        &mut m,
        ("Stalks", "Stalks", root),
        &[("count", 90., 0.), ("length", 0.55, 0.4)],
        &[("color", "#71863c")],
    );
    from_preset(
        &mut m,
        ("Blade", "Blades", stalks),
        &[],
        &[("color", "#76983f")],
    );
    m
}

fn ivy() -> Model {
    let mut m = Model::new("Ivy trunk");
    let root = m.root();
    let trunk = from_preset(
        &mut m,
        ("Trunk", "Trunk", root),
        &[
            ("length", 7., 0.),
            ("radius", 0.36, 0.),
            ("gnarl", 26., 0.),
            ("ridges", 0.3, 0.),
            ("flare", 0.8, 0.),
            ("broken", 1., 0.),
            ("broken_at", 0.55, 0.),
            ("sides", 24., 0.),
        ],
        &[],
    );
    let roots = from_preset(&mut m, ("Roots", "Roots", trunk), &[], &[]);
    let boughs = from_preset(
        &mut m,
        ("Boughs", "Dead boughs", trunk),
        &[
            ("count", 5., 0.),
            ("first", 0.4, 0.),
            ("length", 1.6, 0.5),
            ("broken", 0.7, 0.),
        ],
        &[],
    );
    let vines = from_preset(
        &mut m,
        ("Climber", "Ivy", trunk),
        &[
            ("count", 7., 0.),
            ("turns", 1.4, 0.8),
            ("last", 0.95, 0.4),
            ("wander", 1.1, 0.),
        ],
        &[],
    );
    let shoots = from_preset(
        &mut m,
        ("Twigs", "Shoots", vines),
        &[
            ("interval", 0.16, 0.),
            ("first", 0., 0.),
            ("length", 0.22, 0.5),
            ("radius", 0.003, 0.),
            ("angle", 70., 0.3),
        ],
        &[],
    );
    let leaves = from_preset(
        &mut m,
        ("Leaves", "Ivy leaves", shoots),
        &[
            ("interval", 0.035, 0.),
            ("size", 0.075, 0.3),
            ("width", 1., 0.),
            ("droop", 40., 0.5),
            ("sky", 0.35, 0.),
        ],
        &[("outline", "maple"), ("color", "#3f6b35")],
    );
    photo(&mut m, trunk, "plated", 0.4, Some(2.));
    photo(&mut m, roots, "plated", 0.4, Some(1.));
    photo(&mut m, boughs, "plated", 0.4, Some(1.));
    photo(&mut m, vines, "smooth", 0.5, Some(1.));
    photo(&mut m, leaves, "ivy", 0.5, None);
    m
}

fn low_poly() -> Model {
    let mut m = Model::new("Low-poly tree");
    let root = m.root();
    let g = m.generator_mut(root).expect("every model has one");
    g.set_choice("shading", "faceted");
    let trunk = from_preset(
        &mut m,
        ("Trunk", "Trunk", root),
        &[
            ("length", 2.2, 0.),
            ("radius", 0.24, 0.),
            ("sides", 6., 0.),
            ("gnarl", 14., 0.),
        ],
        &[("color", "#8a5a3c")],
    );
    let forks = from_preset(
        &mut m,
        ("Fork", "Boughs", trunk),
        &[
            ("count", 3., 0.),
            ("repeat", 1., 0.),
            ("angle", 38., 0.25),
            ("length", 1.3, 0.2),
            ("sides", 5., 0.),
            ("detail", 0.3, 0.),
        ],
        &[("color", "#8a5a3c")],
    );
    from_preset(
        &mut m,
        ("Leaf cloud", "Leaf clouds", forks),
        &[("size", 1.5, 0.3), ("rounds", 1., 0.), ("tones", 0.25, 0.)],
        &[("color", "#7db648")],
    );
    m
}

fn chunky() -> Model {
    const BARK: &[(&str, &str)] = &[("color", "#80573d")];
    let mut m = Model::new("Chunky tree");
    let root = m.root();
    let g = m.generator_mut(root).expect("every model has one");
    g.set_choice("shading", "faceted");
    let trunk = from_preset(
        &mut m,
        ("Trunk", "Trunk", root),
        &[
            ("length", 2.6, 0.),
            ("radius", 0.34, 0.),
            ("sides", 7., 0.),
            ("gnarl", 22., 0.),
            ("flare", 0.9, 0.),
            ("detail", 0.4, 0.),
        ],
        BARK,
    );
    from_preset(
        &mut m,
        ("Fork", "Boughs", trunk),
        &[
            ("count", 5., 0.),
            ("repeat", 0., 0.),
            ("angle", 55., 0.15),
            ("length", 1.3, 0.2),
            ("sides", 5., 0.),
            ("detail", 0.4, 0.),
        ],
        BARK,
    );
    from_preset(
        &mut m,
        ("Crown", "Crown", trunk),
        &[("start", 0.85, 0.), ("size", 0.8, 0.), ("lumps", 0.55, 0.)],
        &[],
    );
    m
}

/// Kind, name, the place of what it grows on, and its settings.
type Row = (
    Kind,
    &'static str,
    usize,
    &'static [(&'static str, &'static str)],
    Numbers<'static>,
);
/// An old tree with plates of leaves on winding boughs.
const BLOCK_OAK: [Row; 10] = [
    (
        Kind::Branch,
        "Trunk",
        0,
        &[("mode", "count"), ("color", "#9a6a45")],
        &[
            ("count", 1., 0.),
            ("length", 4.6, 0.),
            ("radius", 0.85, 0.),
            ("angle", 0., 0.),
            ("gravity", 0., 0.),
            ("gnarl", 5., 0.),
            ("flare", 0.9, 0.),
            ("ridges", 0.4, 0.),
            ("sides", 32., 0.),
        ],
    ),
    (
        Kind::Branch,
        "Roots",
        1,
        &[("mode", "count"), ("color", "#9a6a45")],
        &[
            ("count", 12., 0.),
            ("first", 0.04, 0.),
            ("last", 0.1, 0.),
            ("angle", 105., 0.03),
            ("length", 3., 0.25),
            ("gravity", 0.04, 0.),
            ("gnarl", 13., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.36, 0.),
            ("sides", 14., 0.),
        ],
    ),
    (
        Kind::Branch,
        "Boughs",
        1,
        &[("mode", "count"), ("color", "#9a6a45")],
        &[
            ("count", 8., 0.),
            ("first", 0.45, 0.),
            ("last", 0.98, 0.),
            ("angle", 66., 0.12),
            ("length", 3.9, 0.15),
            ("gravity", -0.1, 0.3),
            ("gnarl", 26., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.55, 0.),
            ("sides", 14., 0.),
        ],
    ),
    (
        Kind::Branch,
        "Branches",
        3,
        &[("mode", "count"), ("color", "#9a6a45")],
        &[
            ("count", 4., 0.),
            ("first", 0.45, 0.),
            ("last", 0.98, 0.),
            ("angle", 50., 0.2),
            ("length", 1.6, 0.25),
            ("gravity", -0.2, 0.),
            ("gnarl", 22., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.6, 0.),
            ("sides", 8., 0.),
        ],
    ),
    (
        Kind::Branch,
        "Twigs",
        4,
        &[("mode", "count"), ("color", "#9a6a45")],
        &[
            ("count", 4., 0.),
            ("first", 0.45, 0.),
            ("last", 1., 0.),
            ("angle", 65., 0.2),
            ("length", 0.75, 0.3),
            ("gravity", -0.1, 0.),
            ("gnarl", 22., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.6, 0.),
            ("sides", 6., 0.),
        ],
    ),
    (
        Kind::Canopy,
        "Leaf plates",
        4,
        &[("wraps", "all"), ("color", "#9cc52e"), ("under", "#2f5a1f")],
        &[
            ("start", 0.6, 0.),
            ("size", 0.42, 0.25),
            ("flat", 0.8, 0.),
            ("plate", 0.75, 0.),
            ("lumps", 0.7, 0.),
            ("lump_size", 0.8, 0.),
            ("facet", 0.25, 0.),
            ("facing", 0.25, 0.),
            ("tones", 0.2, 0.),
        ],
    ),
    (
        Kind::Knot,
        "Hollow",
        1,
        &[("form", "hollow")],
        &[
            ("count", 1., 0.),
            ("first", 0.3, 0.),
            ("last", 0.3, 0.),
            ("size", 1., 0.),
            ("size_share", 0., 0.),
            ("stretch", 1.4, 0.),
            ("rise", 0.3, 0.),
            ("rings", 10., 0.),
        ],
    ),
    (
        Kind::Shell,
        "Moss",
        1,
        &[("side", "above"), ("color", "#6d8f26")],
        &[
            ("thickness", 0.05, 0.),
            ("patch", 0.5, 0.),
            ("cover", 0.35, 0.),
        ],
    ),
    (
        Kind::Shell,
        "Moss on roots",
        2,
        &[("side", "above"), ("color", "#6d8f26")],
        &[
            ("thickness", 0.05, 0.),
            ("patch", 0.5, 0.),
            ("cover", 0.22, 0.),
        ],
    ),
    (
        Kind::Shell,
        "Moss on boughs",
        3,
        &[("side", "above"), ("color", "#6d8f26")],
        &[
            ("thickness", 0.05, 0.),
            ("patch", 0.5, 0.),
            ("cover", 0.25, 0.),
            ("end", 0.5, 0.),
        ],
    ),
];

fn block_oak() -> Model {
    let mut m = Model::new("Block oak");
    m.seed = 8;
    let mut ids = vec![m.root()];
    let g = m.generator_mut(ids[0]).expect("every model has one");
    g.set_choice("shading", "blocks");
    for (key, value) in [("block", 0.17), ("sway", 0.015), ("ragged", 0.2)] {
        g.set_number(key, value);
    }
    for (kind, name, on, choices, numbers) in BLOCK_OAK {
        let id = (m.add(kind, name, ids[on])).expect("examples are put together correctly");
        ids.push(id);
        let g = m.generator_mut(id).expect("just added");
        // The hollow is on the side that is seen first.
        g.seed = if kind == Kind::Knot { 9 } else { 0 };
        for &(key, name) in choices {
            g.set_choice(key, name);
        }
        for &(key, value, variance) in numbers {
            g.set_number(key, value);
            if variance > 0. {
                g.change(key, |s| s.variance = Some(variance));
            }
        }
    }
    m
}

fn toy_pine() -> Model {
    let mut m = Model::new("Toy pine");
    let root = m.root();
    let trunk = from_preset(
        &mut m,
        ("Trunk", "Trunk", root),
        &[
            ("length", 4.4, 0.),
            ("radius", 0.2, 0.),
            ("angle", 0., 0.),
            ("gnarl", 4., 0.),
            ("sides", 10., 0.),
        ],
        &[("color", "#7a4f37")],
    );
    from_preset(
        &mut m,
        ("Cone tiers", "Tiers", trunk),
        &[],
        &[("color", "#3f8f62")],
    );
    m
}

fn game_maple() -> Model {
    let mut m = Model::new("Game maple");
    let root = m.root();
    let trunk = from_preset(
        &mut m,
        ("Trunk", "Trunk", root),
        &[
            ("length", 7.5, 0.),
            ("radius", 0.26, 0.),
            ("gnarl", 16., 0.),
            ("flare", 0.7, 0.),
            ("sides", 14., 0.),
        ],
        &[],
    );
    let boughs = from_preset(
        &mut m,
        ("Boughs", "Boughs", trunk),
        &[
            ("count", 20., 0.),
            ("first", 0.24, 0.),
            ("length", 3.9, 0.15),
            ("sides", 7., 0.),
        ],
        &[("crown", "ball")],
    );
    let twigs = from_preset(
        &mut m,
        ("Twig cards", "Twigs", boughs),
        &[
            ("interval", 0.13, 0.),
            ("first", 0.1, 0.),
            ("length", 1.05, 0.3),
        ],
        &[("cards", "always")],
    );
    let leaves = from_preset(
        &mut m,
        ("Maple leaves", "Leaves", twigs),
        &[("interval", 0.1, 0.)],
        &[("color", "#a8662c")],
    );
    photo(&mut m, trunk, "ridged", 0.4, Some(2.));
    photo(&mut m, boughs, "ridged", 0.4, Some(1.));
    photo(&mut m, leaves, "maple", 0.3, None);
    m
}

/// A setting by its key: a number with a variance.
type Numbers<'a> = &'a [(&'a str, f32, f32)];

/// Adds a generator with settings, and curves over the parent.
fn part(
    model: &mut Model,
    (kind, name, parent): (Kind, &str, GeneratorId),
    mode: &str,
    numbers: Numbers<'_>,
    across: &[(&str, &[[f32; 2]])],
) -> GeneratorId {
    let id = model
        .add(kind, name, parent)
        .expect("examples are put together correctly");
    let g = model.generator_mut(id).expect("just added");
    g.set_choice("mode", mode);
    for &(key, value, variance) in numbers {
        g.set_number(key, value);
        g.change(key, |s| s.variance = Some(variance));
    }
    for (key, points) in across {
        g.change(key, |s| s.across = Curve::new(*points));
    }
    id
}

/// Sets what a generator chooses from lists, and its colours.
fn choose(model: &mut Model, id: GeneratorId, choices: &[(&str, &str)]) {
    let g = model
        .generator_mut(id)
        .expect("examples name their own parts");
    for (key, name) in choices {
        g.set_choice(key, name);
    }
}

/// Gives a generator a texture, with this much of its own colour in it. Bark repeats this
/// often around the base.
fn photo(model: &mut Model, id: GeneratorId, texture: &str, tint: f32, tiling: Option<f32>) {
    let g = model
        .generator_mut(id)
        .expect("examples name their own parts");
    g.set_choice("texture", texture);
    g.set_number("tint", tint);
    if let Some(tiling) = tiling {
        g.set_number("tiling", tiling);
    }
}

/// An old oak in the open. For games, its twigs are cards from High on; Cinematic has every leaf.
fn oak() -> Model {
    let mut m = Model::new("Oak");
    m.seed = 6;
    let root = m.root();
    let g = m.generator_mut(root).expect("there is always a tree");
    g.set_number("ambient", 0.85);
    let trunk = grown(
        &mut m,
        (Kind::Branch, "Trunk", root),
        &[
            ("length", 6.4, 0.03),
            ("radius", 0.72, 0.),
            ("angle", 0., 0.),
            ("gravity", -0.3, 0.),
            ("gnarl", 7., 0.),
            ("bends", 4., 0.),
            ("flare", 0.3, 0.),
            ("flare_height", 1.1, 0.),
            ("ridges", 0.7, 0.),
            ("ridge_count", 7., 0.),
            ("sides", 32., 0.),
            ("tiling", 2., 0.),
            ("tint", 0.45, 0.),
            ("reach", 1.25, 0.),
            ("root_height", 1.15, 0.),
            ("uneven", 0.6, 0.),
            ("dirt", 0.7, 0.),
            ("second_share", 0.25, 0.),
            ("relief", 1.5, 0.),
        ],
        &[
            ("color", "#8c7355"),
            ("texture", "craggy"),
            ("body", "sculpted"),
            ("second", "weathered"),
        ],
        &[],
    );
    grown(
        &mut m,
        (Kind::Knot, "Knots", trunk),
        &[
            ("count", 5., 0.),
            ("first", 0.2, 0.),
            ("last", 0.52, 0.),
            ("size", 0.42, 0.35),
            ("rise", 0.2, 0.),
            ("stretch", 1.15, 0.2),
        ],
        &[("form", "burl"), ("mode", "count")],
        &[],
    );
    let boughs = grown(
        &mut m,
        (Kind::Branch, "Boughs", trunk),
        &[
            ("count", 13., 0.),
            ("first", 0.4, 0.),
            ("last", 0.98, 0.),
            ("angle", 74., 0.1),
            ("length", 5.6, 0.1),
            ("gravity", -0.13, 0.3),
            ("gnarl", 18., 0.),
            ("bends", 7., 0.),
            ("zigzag", 13., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.52, 0.),
            ("flare", 0.35, 0.),
            ("sides", 10., 0.),
            ("tiling", 1., 0.),
            ("tint", 0.45, 0.),
            ("second_share", 0.25, 0.),
            ("relief", 1.5, 0.),
        ],
        &[
            ("color", "#8c7355"),
            ("texture", "craggy"),
            ("body", "sculpted"),
            ("second", "weathered"),
            ("mode", "count"),
        ],
        &[
            ("length", &[[0., 1.], [0.3, 1.], [1., 0.62]]),
            ("angle", &[[0., 1.], [1., 0.42]]),
        ],
    );
    let branches = grown(
        &mut m,
        (Kind::Branch, "Branches", boughs),
        &[
            ("interval", 0.45, 0.),
            ("first", 0.28, 0.),
            ("angle", 50., 0.25),
            ("length", 1.9, 0.3),
            ("gravity", -0.08, 0.6),
            ("gnarl", 22., 0.),
            ("zigzag", 10., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.5, 0.),
            ("sides", 5., 0.),
            ("detail", 0.7, 0.),
            ("tint", 0.45, 0.),
            ("second_share", 0.25, 0.),
            ("relief", 1.5, 0.),
            ("tiling", 1., 0.),
        ],
        &[
            ("color", "#8c7355"),
            ("texture", "craggy"),
            ("body", "sculpted"),
            ("second", "weathered"),
            ("mode", "interval"),
        ],
        &[],
    );
    let sprays = grown(
        &mut m,
        (Kind::Branch, "Sprays", branches),
        &[
            ("interval", 0.105, 0.),
            ("first", 0.25, 0.),
            ("angle", 52., 0.3),
            ("length", 0.8, 0.25),
            ("gravity", 0.03, 0.5),
            ("gnarl", 26., 0.),
            ("radius", 0.011, 0.),
            ("sides", 4., 0.),
            ("pictures", 4., 0.),
            ("planes", 1., 0.),
            ("card_fold", 38., 0.),
        ],
        &[
            ("color", "#5d4a36"),
            ("cards", "games"),
            ("mode", "interval"),
        ],
        &[],
    );
    let shoots = grown(
        &mut m,
        (Kind::Branch, "Shoots", sprays),
        &[
            ("interval", 0.09, 0.),
            ("first", 0.12, 0.),
            ("angle", 52., 0.3),
            ("length", 0.3, 0.3),
            ("gnarl", 20., 0.),
            ("radius", 0.004, 0.),
            ("sides", 3., 0.),
        ],
        &[("color", "#5d4a36"), ("mode", "interval")],
        &[],
    );
    grown(
        &mut m,
        (Kind::Leaf, "Leaves", shoots),
        &[
            ("interval", 0.042, 0.),
            ("first", 0.2, 0.),
            ("angle", 58., 0.3),
            ("size", 0.145, 0.25),
            ("width", 0.75, 0.15),
            ("sky", 0.55, 0.),
            ("droop", 18., 0.8),
            ("tint", 0.8, 0.),
            ("tones", 0.35, 0.),
            ("soft", 0.55, 0.),
        ],
        &[
            ("outline", "oak"),
            ("texture", "oak"),
            ("color", "#4c6e2b"),
            ("mode", "interval"),
        ],
        &[],
    );
    grown(
        &mut m,
        (Kind::Shell, "Moss on trunk", trunk),
        &[
            ("tint", 0.8, 0.),
            ("thickness", 0.03, 0.),
            ("detail", 0.8, 0.),
            ("lumps", 0.8, 0.),
            ("cover", 0.42, 0.),
            ("end", 0.4, 0.),
            ("patch", 0.3, 0.),
        ],
        &[("side", "north"), ("texture", "moss"), ("color", "#525c24")],
        &[],
    );
    grown(
        &mut m,
        (Kind::Shell, "Moss on boughs", boughs),
        &[
            ("tint", 0.5, 0.),
            ("thickness", 0.018, 0.),
            ("detail", 0.6, 0.),
            ("lumps", 0.8, 0.),
            ("cover", 0.34, 0.),
            ("end", 0.45, 0.),
            ("patch", 0.3, 0.),
        ],
        &[("side", "above"), ("texture", "moss"), ("color", "#64722a")],
        &[],
    );
    m
}

/// A part with settings of every kind.
fn grown(
    model: &mut Model,
    (kind, name, parent): (Kind, &str, GeneratorId),
    numbers: Numbers<'_>,
    choices: &[(&str, &str)],
    across: &[(&str, &[[f32; 2]])],
) -> GeneratorId {
    let id = model
        .add(kind, name, parent)
        .expect("examples are put together correctly");
    let g = model.generator_mut(id).expect("just added");
    // The seed of the model alone decides, as it was chosen by its looks.
    g.seed = 0;
    for (key, name) in choices {
        g.set_choice(key, name);
    }
    for &(key, value, variance) in numbers {
        g.set_number(key, value);
        g.change(key, |s| s.variance = (variance > 0.).then_some(variance));
    }
    for (key, points) in across {
        g.change(key, |s| s.across = Curve::new(*points));
    }
    id
}

/// An old cherry in blossom: a leaning, twisted trunk that forks low, and long limbs.
fn sakura() -> Model {
    let mut m = Model::new("Sakura");
    m.seed = 7;
    let root = m.root();
    let g = m.generator_mut(root).expect("there is always a tree");
    g.set_number("ambient", 0.55);
    let trunk = grown(
        &mut m,
        (Kind::Branch, "Trunk", root),
        &[
            ("length", 3.6, 0.02),
            ("radius", 0.43, 0.),
            ("angle", 17., 0.),
            ("gravity", -0.25, 0.),
            ("gnarl", 15., 0.),
            ("bends", 3., 0.),
            ("ridges", 0.9, 0.),
            ("ridge_count", 8., 0.),
            ("flare", 0.35, 0.),
            ("flare_height", 2.6, 0.),
            ("reach", 1.15, 0.),
            ("root_height", 0.75, 0.),
            ("uneven", 0.8, 0.),
            ("dirt", 0.5, 0.),
            ("tiling", 2., 0.),
            ("sides", 28., 0.),
            ("winding", 38., 0.),
            ("tint", 0.7, 0.),
            ("second_share", 0.38, 0.),
            ("relief", 1.8, 0.),
        ],
        &[
            ("texture", "cherry"),
            ("color", "#5a3529"),
            ("body", "sculpted"),
            ("second", "craggy"),
        ],
        &[],
    );
    let g = m.generator_mut(trunk).expect("just added");
    g.change("radius", |s| {
        s.along = Curve::new([[0., 1.], [0.6, 0.84], [0.92, 0.66], [0.96, 0.3], [1., 0.03]])
    });
    let limbs = grown(
        &mut m,
        (Kind::Branch, "Limbs", trunk),
        &[
            ("count", 4., 0.),
            ("first", 0.66, 0.),
            ("last", 0.94, 0.),
            ("spiral", 150., 0.),
            ("angle", 56., 0.22),
            ("length", 7.2, 0.12),
            ("gravity", 0.02, 0.4),
            ("gnarl", 30., 0.),
            ("bends", 6., 0.),
            ("zigzag", 14., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.78, 0.),
            ("flare", 0.3, 0.),
            ("sides", 12., 0.),
            ("tiling", 1., 0.),
            ("ridges", 0.12, 0.),
            ("ridge_count", 4., 0.),
            ("tint", 0.7, 0.),
            ("second_share", 0.38, 0.),
            ("relief", 1.8, 0.),
        ],
        &[
            ("texture", "cherry"),
            ("color", "#5a3529"),
            ("body", "sculpted"),
            ("second", "craggy"),
            ("mode", "count"),
        ],
        &[("angle", &[[0., 1.], [0.7, 0.8], [1., 0.3]])],
    );
    let boughs = grown(
        &mut m,
        (Kind::Branch, "Boughs", limbs),
        &[
            ("interval", 0.4, 0.),
            ("first", 0.2, 0.),
            ("angle", 52., 0.25),
            ("length", 2.6, 0.3),
            ("gravity", -0.08, 0.4),
            ("gnarl", 26., 0.),
            ("bends", 4., 0.),
            ("zigzag", 12., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.5, 0.),
            ("flare", 0.25, 0.),
            ("sides", 6., 0.),
            ("detail", 0.8, 0.),
            ("tint", 0.7, 0.),
            ("second_share", 0.38, 0.),
            ("relief", 1.8, 0.),
        ],
        &[
            ("texture", "cherry"),
            ("color", "#5a3529"),
            ("body", "sculpted"),
            ("second", "craggy"),
            ("mode", "interval"),
        ],
        &[("length", &[[0., 0.8], [0.35, 1.], [1., 0.4]])],
    );
    let twigs = grown(
        &mut m,
        (Kind::Branch, "Twigs", boughs),
        &[
            ("interval", 0.043, 0.),
            ("first", 0.05, 0.),
            ("angle", 55., 0.4),
            ("length", 0.5, 0.3),
            ("gravity", -0.05, 0.6),
            ("gnarl", 26., 0.),
            ("radius", 0.007, 0.),
            ("sides", 4., 0.),
            ("pictures", 4., 0.),
            ("planes", 2., 0.),
            ("card_fold", 0., 0.),
        ],
        &[
            ("color", "#4a2f27"),
            ("cards", "games"),
            ("mode", "interval"),
        ],
        &[],
    );
    let spurs = grown(
        &mut m,
        (Kind::Branch, "Spurs", twigs),
        &[
            ("interval", 0.05, 0.),
            ("first", 0.05, 0.),
            ("angle", 60., 0.3),
            ("length", 0.13, 0.5),
            ("gnarl", 20., 0.),
            ("radius", 0.004, 0.),
            ("sides", 3., 0.),
        ],
        &[("color", "#5a3a30"), ("mode", "interval")],
        &[],
    );
    grown(
        &mut m,
        (Kind::Leaf, "Blossoms", spurs),
        &[
            ("interval", 0.06, 0.),
            ("first", 0.2, 0.),
            ("angle", 50., 0.6),
            ("size", 0.11, 0.25),
            ("width", 0.95, 0.1),
            ("droop", 10., 0.8),
            ("sky", 0.35, 0.),
            ("tint", 0.6, 0.),
            ("tones", 0.05, 0.),
            ("soft", 0.75, 0.),
        ],
        &[
            ("style", "crossed"),
            ("texture", "blossom"),
            ("color", "#f7a9b4"),
            ("mode", "interval"),
        ],
        &[],
    );
    grown(
        &mut m,
        (Kind::Leaf, "Young leaves", twigs),
        &[
            ("count", 1., 0.),
            ("knockout", 0.55, 0.),
            ("first", 0.9, 0.),
            ("angle", 38., 0.4),
            ("size", 0.085, 0.3),
            ("width", 0.42, 0.1),
            ("droop", 5., 0.8),
            ("tint", 0.8, 0.),
            ("tones", 0.3, 0.),
        ],
        &[
            ("texture", "toothed"),
            ("color", "#8d7a34"),
            ("mode", "count"),
        ],
        &[],
    );
    m
}

fn birch() -> Model {
    use Kind::{Branch, Leaf};
    let mut m = Model::new("Birch");
    let root = m.root();
    let trunk = part(
        &mut m,
        (Branch, "Trunk", root),
        "count",
        &[
            ("angle", 2., 0.),
            ("length", 14., 0.1),
            ("radius", 0.17, 0.),
            ("gnarl", 12., 0.),
            ("gravity", -0.2, 0.),
            ("flare", 0.4, 0.),
            ("flare_height", 0.25, 0.),
            ("sides", 16., 0.),
        ],
        &[],
    );
    let boughs = part(
        &mut m,
        (Branch, "Boughs", trunk),
        "interval",
        &[
            ("interval", 0.27, 0.),
            ("first", 0.22, 0.),
            ("angle", 46., 0.2),
            ("length", 3.6, 0.25),
            ("gravity", 0.06, 1.),
            ("gnarl", 20., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.36, 0.),
            ("sides", 7., 0.),
        ],
        &[("length", &[[0., 0.75], [0.25, 1.], [1., 0.18]])],
    );
    let twigs = part(
        &mut m,
        (Branch, "Hanging twigs", boughs),
        "interval",
        &[
            ("interval", 0.1, 0.),
            ("first", 0.2, 0.),
            ("angle", 48., 0.3),
            ("length", 1.25, 0.35),
            ("gravity", 0.75, 0.25),
            ("gnarl", 14., 0.),
            ("radius", 0.005, 0.),
            ("sides", 4., 0.),
        ],
        &[],
    );
    let leaves = part(
        &mut m,
        (Leaf, "Leaves", twigs),
        "interval",
        &[
            ("interval", 0.045, 0.),
            ("first", 0.1, 0.),
            ("angle", 60., 0.3),
            ("size", 0.085, 0.2),
            ("width", 0.75, 0.1),
            ("sky", 0.25, 0.),
            ("droop", 30., 0.6),
        ],
        &[],
    );
    choose(&mut m, trunk, &[("color", "#d9d5cb")]);
    choose(&mut m, boughs, &[("color", "#a39a8d")]);
    choose(&mut m, twigs, &[("color", "#5b4336"), ("cards", "far")]);
    choose(&mut m, leaves, &[("outline", "drop"), ("color", "#83a548")]);
    photo(&mut m, trunk, "patchy", 0.6, Some(1.));
    photo(&mut m, boughs, "smooth", 0.6, Some(1.));
    photo(&mut m, leaves, "toothed", 0.9, None);
    m
}

fn spruce() -> Model {
    use Kind::{Branch, Leaf};
    let mut m = Model::new("Spruce");
    let root = m.root();
    let trunk = part(
        &mut m,
        (Branch, "Trunk", root),
        "count",
        &[
            ("angle", 0., 0.),
            ("length", 13., 0.08),
            ("radius", 0.2, 0.),
            ("gnarl", 3., 0.),
            ("flare", 0.45, 0.),
            ("flare_height", 0.3, 0.),
            ("sides", 14., 0.),
        ],
        &[],
    );
    let boughs = part(
        &mut m,
        (Branch, "Whorls", trunk),
        "interval",
        &[
            ("interval", 0.36, 0.),
            ("together", 6., 0.),
            ("first", 0.09, 0.),
            ("last", 0.985, 0.),
            ("spiral", 31., 0.),
            ("angle", 92., 0.08),
            ("length", 2.9, 0.14),
            ("gravity", 0.08, 0.6),
            ("gnarl", 9., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.26, 0.),
            ("sides", 5., 0.),
        ],
        &[
            ("length", &[[0., 1.], [1., 0.07]]),
            ("angle", &[[0., 1.], [1., 0.5]]),
        ],
    );
    let twigs = part(
        &mut m,
        (Branch, "Twigs", boughs),
        "interval",
        &[
            ("interval", 0.12, 0.),
            ("together", 2., 0.),
            ("spiral", 14., 0.),
            ("first", 0.12, 0.),
            ("angle", 52., 0.12),
            ("length", 0.62, 0.2),
            ("gravity", 0.12, 0.),
            ("gnarl", 8., 0.),
            ("radius", 0.004, 0.),
            ("sides", 3., 0.),
        ],
        &[("length", &[[0., 0.8], [0.3, 1.], [1., 0.3]])],
    );
    let leaves = part(
        &mut m,
        (Leaf, "Needles", twigs),
        "interval",
        &[
            ("interval", 0.026, 0.),
            ("together", 3., 0.),
            ("angle", 50., 0.2),
            ("size", 0.065, 0.2),
            ("width", 0.16, 0.),
            ("fold", 0., 0.),
            ("droop", 0., 0.),
            ("sky", 0.2, 0.),
            ("stalk", 0., 0.),
        ],
        &[],
    );
    choose(&mut m, trunk, &[("color", "#6d5546")]);
    choose(&mut m, boughs, &[("color", "#69503f")]);
    choose(&mut m, twigs, &[("color", "#6d543c"), ("cards", "far")]);
    choose(
        &mut m,
        leaves,
        &[("outline", "needle"), ("color", "#3d5f3a")],
    );
    photo(&mut m, trunk, "scaly", 0.4, Some(1.));
    photo(&mut m, boughs, "scaly", 0.5, Some(1.));
    m
}

fn shrub() -> Model {
    use Kind::{Branch, Leaf};
    let mut m = Model::new("Shrub");
    let root = m.root();
    let stems = part(
        &mut m,
        (Branch, "Stems", root),
        "count",
        &[
            ("count", 11., 0.),
            ("angle", 34., 0.6),
            ("length", 1.7, 0.25),
            ("radius", 0.022, 0.2),
            ("gnarl", 28., 0.),
            ("gravity", -0.1, 1.),
            ("sides", 7., 0.),
        ],
        &[],
    );
    let twigs = part(
        &mut m,
        (Branch, "Twigs", stems),
        "interval",
        &[
            ("interval", 0.09, 0.),
            ("first", 0.2, 0.),
            ("angle", 46., 0.25),
            ("length", 0.55, 0.35),
            ("gnarl", 24., 0.),
            ("radius", 0.005, 0.),
            ("sides", 4., 0.),
        ],
        &[("length", &[[0., 1.], [1., 0.45]])],
    );
    let leaves = part(
        &mut m,
        (Leaf, "Leaves", twigs),
        "interval",
        &[
            ("interval", 0.036, 0.),
            ("together", 2., 0.),
            ("spiral", 90., 0.),
            ("angle", 55., 0.2),
            ("size", 0.062, 0.25),
            ("width", 0.55, 0.1),
            ("sky", 0.45, 0.),
        ],
        &[],
    );
    choose(&mut m, twigs, &[("cards", "far")]);
    choose(&mut m, leaves, &[("color", "#6a9440")]);
    photo(&mut m, stems, "smooth", 0.4, Some(1.));
    photo(&mut m, leaves, "round", 0.6, None);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_can_be_saved() {
        for e in &EXAMPLES {
            let model = (e.model)();
            assert_eq!(model.name, e.name);
            assert_eq!(Model::from_json(&model.to_json()).unwrap(), model);
        }
    }
}
