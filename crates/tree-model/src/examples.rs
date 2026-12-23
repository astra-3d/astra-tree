//! Plants to start from. Each is made of the same few generators, with other settings.

mod garden;
mod pine;

use crate::material::{Material, Step};
use crate::{Curve, GeneratorId, Kind, Limb, Model, Value};

/// Kinds of plants, as people look for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Group {
    Trees,
    Conifers,
    Exotic,
    Bushes,
    Grasses,
    Flowers,
    Stylized,
}
impl Group {
    /// All of them, in the order of the library.
    pub const ALL: [Self; 7] = [
        Self::Trees,
        Self::Conifers,
        Self::Exotic,
        Self::Bushes,
        Self::Grasses,
        Self::Flowers,
        Self::Stylized,
    ];
    /// What the library calls it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Trees => "Trees",
            Self::Conifers => "Conifers",
            Self::Exotic => "Exotic",
            Self::Bushes => "Bushes",
            Self::Grasses => "Grasses",
            Self::Flowers => "Flowers",
            Self::Stylized => "Stylized",
        }
    }
}

/// A plant to start from.
pub struct Example {
    /// Its name.
    pub name: &'static str,
    /// Where people look for it.
    pub group: Group,
    /// What it shows.
    pub about: &'static str,
    /// Makes it.
    pub model: fn() -> Model,
}

/// All examples.
pub const EXAMPLES: [Example; 49] = [
    Example {
        name: "Oak",
        group: Group::Trees,
        about: "An old tree, sculpted with its roots, knots and moss. Every leaf at Cinematic, 30,000 triangles for games at High.",
        model: oak,
    },
    Example {
        name: "Birch",
        group: Group::Trees,
        about: "A slender trunk with hanging twigs.",
        model: garden::birch,
    },
    Example {
        name: "Spruce",
        group: Group::Conifers,
        about: "Whorls of boughs that become shorter towards the top.",
        model: garden::spruce,
    },
    Example {
        name: "Shrub",
        group: Group::Bushes,
        about: "Many stems from one place.",
        model: garden::shrub,
    },
    Example {
        name: "Palm",
        group: Group::Exotic,
        about: "Fronds with many leaflets on a ringed trunk.",
        model: palm,
    },
    Example {
        name: "Grass",
        group: Group::Grasses,
        about: "A clump of single blades.",
        model: grass,
    },
    Example {
        name: "Ivy trunk",
        group: Group::Trees,
        about: "A broken trunk with vines that carry leaves.",
        model: ivy,
    },
    Example {
        name: "Low-poly tree",
        group: Group::Stylized,
        about: "Forks with faceted leaf clouds.",
        model: low_poly,
    },
    Example {
        name: "Chunky tree",
        group: Group::Stylized,
        about: "A stout trunk with one crown in large faces, light above and dark below.",
        model: chunky,
    },
    Example {
        name: "Block oak",
        group: Group::Stylized,
        about: "An old mossy tree of cubes with plates of leaves. Any plant can be made of them.",
        model: block_oak,
    },
    Example {
        name: "Toy pine",
        group: Group::Stylized,
        about: "A stylized conifer made of cones.",
        model: toy_pine,
    },
    Example {
        name: "Game maple",
        group: Group::Trees,
        about: "Every twig is a card, ready for a game.",
        model: game_maple,
    },
    Example {
        name: "Old stump",
        group: Group::Trees,
        about: "Torn wood, moss, mushrooms and a hollow, among fallen leaves.",
        model: stump,
    },
    Example {
        name: "Sunflower",
        group: Group::Flowers,
        about: "Petals and seeds on a zone, which side stems repeat.",
        model: sunflower,
    },
    Example {
        name: "Sakura",
        group: Group::Trees,
        about: "An old cherry in blossom, leaning and twisted, for games at High.",
        model: sakura,
    },
    Example {
        name: "Pine",
        group: Group::Conifers,
        about: "An old Scots pine, orange above and grey below, for games at High.",
        model: pine::pine,
    },
    Example {
        name: "Red maple",
        group: Group::Trees,
        about: "A round crown in red, green in summer.",
        model: garden::red_maple,
    },
    Example {
        name: "Golden ash",
        group: Group::Trees,
        about: "A tall crown of narrow leaves in gold.",
        model: garden::golden_ash,
    },
    Example {
        name: "Beech",
        group: Group::Trees,
        about: "A wide dome on smooth grey bark.",
        model: garden::beech,
    },
    Example {
        name: "Linden",
        group: Group::Trees,
        about: "A dense crown that narrows towards the top.",
        model: garden::linden,
    },
    Example {
        name: "Poplar",
        group: Group::Trees,
        about: "A slender column, for avenues.",
        model: garden::poplar,
    },
    Example {
        name: "Weeping willow",
        group: Group::Trees,
        about: "Long whips with narrow leaves that hang to the ground.",
        model: garden::willow,
    },
    Example {
        name: "Acacia",
        group: Group::Trees,
        about: "A flat umbrella over a bent trunk, as in the savanna.",
        model: garden::acacia,
    },
    Example {
        name: "Olive",
        group: Group::Trees,
        about: "An old twisted trunk under silvery leaves, with fruit.",
        model: garden::olive,
    },
    Example {
        name: "Apple tree",
        group: Group::Trees,
        about: "A low round crown full of apples.",
        model: garden::apple,
    },
    Example {
        name: "Blue spruce",
        group: Group::Conifers,
        about: "An even cone of blue needles.",
        model: garden::blue_spruce,
    },
    Example {
        name: "Fir",
        group: Group::Conifers,
        about: "Tall and dark, with boughs that hang a little.",
        model: garden::fir,
    },
    Example {
        name: "Larch",
        group: Group::Conifers,
        about: "A conifer that turns gold and loses its needles.",
        model: garden::larch,
    },
    Example {
        name: "Cypress",
        group: Group::Conifers,
        about: "A narrow dark flame, as in the south.",
        model: garden::cypress,
    },
    Example {
        name: "Banana plant",
        group: Group::Exotic,
        about: "Broad torn leaves on soft stems.",
        model: garden::banana,
    },
    Example {
        name: "Bamboo",
        group: Group::Exotic,
        about: "A stand of jointed canes.",
        model: garden::bamboo,
    },
    Example {
        name: "Cactus",
        group: Group::Exotic,
        about: "A ribbed column with arms, thorns and blooms.",
        model: garden::cactus,
    },
    Example {
        name: "Agave",
        group: Group::Exotic,
        about: "A rosette of thick pointed leaves.",
        model: garden::agave,
    },
    Example {
        name: "Boxwood",
        group: Group::Bushes,
        about: "A dense evergreen ball.",
        model: garden::boxwood,
    },
    Example {
        name: "Hydrangea",
        group: Group::Bushes,
        about: "Large leaves under round heads of blue flowers.",
        model: garden::hydrangea,
    },
    Example {
        name: "Rose bush",
        group: Group::Bushes,
        about: "Red roses, petal by petal.",
        model: garden::rose_bush,
    },
    Example {
        name: "Berry bush",
        group: Group::Bushes,
        about: "Red berries among round leaves.",
        model: garden::berry_bush,
    },
    Example {
        name: "Juniper",
        group: Group::Bushes,
        about: "Low and wide, with blue-green needles.",
        model: garden::juniper,
    },
    Example {
        name: "Lavender",
        group: Group::Bushes,
        about: "Violet spikes over grey leaves.",
        model: garden::lavender,
    },
    Example {
        name: "Fern",
        group: Group::Bushes,
        about: "Arching fronds with young ones rolled up between them.",
        model: garden::fern,
    },
    Example {
        name: "Meadow grass",
        group: Group::Grasses,
        about: "Low grass with ripe stalks above it.",
        model: garden::meadow,
    },
    Example {
        name: "Wheat",
        group: Group::Grasses,
        about: "Ripe ears with beards.",
        model: garden::wheat,
    },
    Example {
        name: "Reeds",
        group: Group::Grasses,
        about: "Tall leaves with cattails, for the edge of water.",
        model: garden::reeds,
    },
    Example {
        name: "Pampas grass",
        group: Group::Grasses,
        about: "A fountain of leaves with pale plumes.",
        model: garden::feather_grass,
    },
    Example {
        name: "Daisies",
        group: Group::Flowers,
        about: "White petals around yellow hearts.",
        model: garden::daisy,
    },
    Example {
        name: "Poppies",
        group: Group::Flowers,
        about: "Red cups on thin stalks.",
        model: garden::poppy,
    },
    Example {
        name: "Tulips",
        group: Group::Flowers,
        about: "Closed cups over broad leaves, in spring.",
        model: garden::tulip,
    },
    Example {
        name: "Cornflowers",
        group: Group::Flowers,
        about: "Blue flowers with fringed petals.",
        model: garden::cornflower,
    },
    Example {
        name: "Foxglove",
        group: Group::Flowers,
        about: "Tall spikes of purple bells.",
        model: garden::foxglove,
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
        &[
            ("outline", "oak"),
            ("color", "#a5672f"),
            ("cycle", "evergreen"),
        ],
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
        &[("interval", 0.055, 0.), ("size", 0.17, 0.2)],
        &[("color", "#a8662c")],
    );
    photo(&mut m, trunk, "ridged", 0.4, Some(2.));
    photo(&mut m, boughs, "ridged", 0.4, Some(1.));
    photo(&mut m, leaves, "maple", 0.3, None);
    m
}

/// A setting by its key: a number with a variance.
type Numbers<'a> = &'a [(&'a str, f32, f32)];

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
            ("reach", 1.05, 0.),
            ("root_height", 1.25, 0.),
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
        &[("form", "scar"), ("mode", "count")],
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
            ("autumn", "#a8682c"),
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

/// A node of a material: what it does, its inputs by the number of the node that they come from,
/// its numbers, and its colours and choices. The first one has the number 1.
type Made<'a> = (
    Step,
    &'a [(&'a str, u32)],
    &'a [(&'a str, f32)],
    &'a [(&'a str, &'a str)],
);
/// Puts a material together. The last node is what is seen.
fn made(name: &str, nodes: &[Made<'_>]) -> Material {
    let mut m = Material::new(name);
    let scan = m.nodes()[1].id;
    m.remove(&[scan]);
    let mut ids = Vec::new();
    for (step, inputs, numbers, texts) in nodes {
        let id = m.add(*step).expect("there are few");
        let from = |i: u32| i as usize - 1;
        for &(key, i) in *inputs {
            m.connect(id, key, Some(ids[from(i)]))
                .expect("materials are put together correctly");
        }
        ids.push(id);
        let node = m.node_mut(id).expect("just added");
        for &(key, v) in *numbers {
            node.set(key, Value::Number(v));
        }
        for &(key, v) in *texts {
            node.set(key, Value::Text(v.into()));
        }
    }
    let output = m.output().id;
    m.connect(output, "layer", ids.last().copied())
        .expect("the last one is a layer");
    m.arrange();
    m
}

/// The bark of an old cherry: reddish and silvery with pale lines across it, dark and cracked in
/// its folds, with a little moss at its foot.
fn old_cherry() -> Material {
    made(
        "Old cherry",
        &[
            (
                Step::Scan,
                &[],
                &[("tint", 0.8), ("depth", 1.6)],
                &[("scan", "cherry"), ("color", "#3c231c")],
            ),
            (
                Step::Noise,
                &[],
                &[("size", 0.22), ("amount", 0.36), ("soft", 0.6)],
                &[],
            ),
            (
                Step::Adjust,
                &[("layer", 1), ("mask", 2)],
                &[("light", 1.3), ("colorful", 1.3)],
                &[],
            ),
            (
                Step::Noise,
                &[],
                &[("size", 0.4), ("amount", 0.52), ("soft", 0.7)],
                &[],
            ),
            (
                Step::Adjust,
                &[("layer", 3), ("mask", 4)],
                &[("light", 1.35), ("colorful", 0.25), ("rough", 0.85)],
                &[],
            ),
            (
                Step::Plain,
                &[],
                &[("rough", 0.75), ("grain", 0.9)],
                &[("color", "#8f8078")],
            ),
            (
                Step::Plain,
                &[],
                &[("rough", 0.8), ("grain", 0.7)],
                &[("color", "#766660")],
            ),
            (
                Step::Marks,
                &[],
                &[
                    ("size", 0.07),
                    ("thin", 9.),
                    ("amount", 0.31),
                    ("soft", 0.9),
                ],
                &[],
            ),
            (
                Step::Settle,
                &[("on", 5), ("top", 7), ("mask", 8)],
                &[("amount", 0.62), ("thick", 2.)],
                &[],
            ),
            (
                Step::Marks,
                &[],
                &[
                    ("size", 0.13),
                    ("thin", 11.),
                    ("amount", 0.27),
                    ("soft", 0.6),
                ],
                &[],
            ),
            (
                Step::Settle,
                &[("on", 9), ("top", 6), ("mask", 10)],
                &[("amount", 0.65), ("thick", 3.)],
                &[],
            ),
            (
                Step::Scan,
                &[],
                &[("tint", 0.85), ("depth", 1.1), ("size", 0.8)],
                &[("scan", "craggy"), ("color", "#35231d")],
            ),
            (
                Step::Place,
                &[],
                &[("amount", 0.45), ("soft", 0.5)],
                &[("where", "hollows")],
            ),
            (
                Step::Noise,
                &[],
                &[("size", 0.35), ("amount", 0.55), ("soft", 0.8)],
                &[],
            ),
            (
                Step::Combine,
                &[("first", 13), ("second", 14)],
                &[],
                &[("how", "both")],
            ),
            (
                Step::Blend,
                &[("first", 11), ("second", 12), ("mask", 15)],
                &[("share", 0.8), ("soft", 0.45)],
                &[],
            ),
            (
                Step::Place,
                &[],
                &[("amount", 0.42), ("soft", 0.6)],
                &[("where", "hollows")],
            ),
            (
                Step::Adjust,
                &[("layer", 16), ("mask", 17)],
                &[("light", 0.45)],
                &[],
            ),
            (
                Step::Place,
                &[],
                &[("amount", 0.4), ("soft", 0.8)],
                &[("where", "foot")],
            ),
            (
                Step::Place,
                &[("layer", 16)],
                &[("amount", 0.55), ("soft", 0.6)],
                &[("where", "cracks")],
            ),
            (
                Step::Combine,
                &[("first", 19), ("second", 20)],
                &[],
                &[("how", "both")],
            ),
            (
                Step::Scan,
                &[],
                &[("tint", 0.85), ("size", 0.5)],
                &[("scan", "moss"), ("color", "#37331d")],
            ),
            (
                Step::Settle,
                &[("on", 18), ("top", 22), ("mask", 21)],
                &[("amount", 0.6), ("thick", 6.)],
                &[],
            ),
        ],
    )
}

/// Petals from pink to nearly white, and red where they meet.
fn petals() -> Material {
    made(
        "Petals",
        &[
            (Step::Own, &[], &[("tint", 0.6)], &[("color", "#d794a3")]),
            (
                Step::Noise,
                &[],
                &[("size", 0.9), ("amount", 0.5), ("soft", 0.9)],
                &[],
            ),
            (
                Step::Adjust,
                &[("layer", 1), ("mask", 2)],
                &[("light", 1.1), ("colorful", 0.72)],
                &[],
            ),
            (
                Step::Place,
                &[("layer", 1)],
                &[("amount", 0.3), ("soft", 0.55)],
                &[("where", "cracks")],
            ),
            (
                Step::Adjust,
                &[("layer", 3), ("mask", 4)],
                &[("light", 0.76), ("colorful", 2.)],
                &[],
            ),
        ],
    )
}

/// Leaves that just came out: golden, with a darker edge.
fn young_leaf() -> Material {
    made(
        "Young leaf",
        &[
            (Step::Own, &[], &[("tint", 0.75)], &[("color", "#b5802c")]),
            (
                Step::Part,
                &[],
                &[("amount", 0.42), ("soft", 0.9)],
                &[("where", "edge")],
            ),
            (
                Step::Adjust,
                &[("layer", 1), ("mask", 2)],
                &[("light", 0.75), ("colorful", 1.25)],
                &[],
            ),
        ],
    )
}

/// Limbs from points in metres and the radius there, each on the parent or on one before it.
fn drawn(limbs: &[(Option<u16>, &[[f32; 4]])]) -> Vec<Limb> {
    let limb = |&(on, points): &(Option<u16>, &[[f32; 4]])| Limb {
        on,
        number: None,
        roll: 0.,
        points: points.to_vec(),
    };
    limbs.iter().map(limb).collect()
}

/// An old cherry in blossom: a leaning, twisted trunk that forks low, and long limbs. Both were
/// drawn; boughs and blossoms grow on them by chance.
fn sakura() -> Model {
    let mut m = Model::new("Sakura");
    m.seed = 7;
    let root = m.root();
    let mut keep = |of: Material| m.add_material(of).expect("there are few");
    let [bark, petals, young] = [old_cherry(), petals(), young_leaf()].map(&mut keep);
    let g = m.generator_mut(root).expect("there is always a tree");
    g.set_number("ambient", 0.35);
    let trunk = grown(
        &mut m,
        (Kind::Branch, "Trunk", root),
        &[
            ("ridges", 1., 0.),
            ("ridge_count", 7., 0.),
            ("flare", 0.3, 0.),
            ("flare_height", 3.2, 0.),
            ("reach", 0.75, 0.),
            ("root_height", 0.8, 0.),
            ("uneven", 1., 0.),
            ("dirt", 0., 0.),
            ("tiling", 2., 0.),
            ("sides", 28., 0.),
            ("winding", 38., 0.),
        ],
        &[("texture", "cherry"), ("body", "sculpted")],
        &[],
    );
    m.generator_mut(trunk).expect("just added").material = Some(bark);
    m.generator_mut(trunk).expect("just added").drawn = drawn(&[(
        None,
        &[
            [0.026, 0., -0.018, 0.459],
            [-0.063, 0.637, 0.043, 0.446],
            [-0.011, 1.274, 0.007, 0.433],
            [0.137, 1.815, -0.094, 0.363],
            [0.168, 2.197, -0.115, 0.299],
            [0.095, 2.58, -0.065, 0.261],
            [-0.026, 2.994, 0.018, 0.229],
            [-0.168, 3.344, 0.115, 0.191],
            [-0.289, 3.631, 0.198, 0.153],
        ],
    )]);
    let limbs = grown(
        &mut m,
        (Kind::Branch, "Limbs", trunk),
        &[
            ("flare", 0.1, 0.),
            ("sides", 10., 0.),
            ("tiling", 1., 0.),
            ("ridges", 0.12, 0.),
            ("ridge_count", 4., 0.),
        ],
        &[("texture", "cherry"), ("body", "sculpted")],
        &[],
    );
    m.generator_mut(limbs).expect("just added").material = Some(bark);
    m.generator_mut(limbs).expect("just added").drawn = drawn(&[
        (
            None,
            &[
                [0.2, 2.548, -0.137, 0.217],
                [0.526, 2.917, -0.36, 0.198],
                [0.896, 3.185, -0.552, 0.178],
                [1.134, 3.554, -0.655, 0.166],
                [1.423, 3.745, -0.853, 0.153],
                [1.66, 4.025, -1.014, 0.14],
                [1.896, 4.318, -1.176, 0.119],
                [2.24, 4.554, -1.351, 0.085],
                [2.584, 4.828, -1.525, 0.055],
                [3.117, 5.096, -1.648, 0.035],
                [3.651, 5.35, -1.771, 0.001],
            ],
        ),
        (
            None,
            &[
                [-0.168, 3.312, 0.115, 0.172],
                [-0.056, 3.854, -0.083, 0.166],
                [0.152, 4.318, -0.286, 0.153],
                [0.36, 4.682, -0.489, 0.134],
                [0.672, 4.968, -0.823, 0.102],
                [0.987, 5.255, -1.039, 0.07],
                [1.22, 5.478, -1.319, 0.035],
                [1.505, 5.732, -1.635, 0.001],
            ],
        ),
        (
            Some(1),
            &[
                [0.281, 4.573, -0.435, 0.11],
                [0.375, 5.064, -0.377, 0.093],
                [0.263, 5.541, -0.18, 0.077],
                [0.256, 5.892, -0.054, 0.055],
                [0.087, 6.274, 0.183, 0.042],
                [0.064, 6.688, 0.32, 0.024],
                [-0.062, 6.994, 0.406, 0.001],
            ],
        ),
        (
            None,
            &[
                [0.2, 1.924, -0.137, 0.268],
                [0.687, 2.325, -0.349, 0.274],
                [1.059, 2.631, -0.482, 0.242],
                [1.484, 2.917, -0.652, 0.21],
                [1.88, 3.038, -0.862, 0.178],
                [2.276, 3.025, -1.072, 0.14],
                [2.648, 2.783, -1.206, 0.085],
                [3.125, 2.643, -1.411, 0.062],
                [3.655, 2.643, -1.652, 0.042],
                [4.132, 2.357, -1.857, 0.029],
                [4.503, 1.975, -1.99, 0.018],
                [4.793, 1.497, -2.188, 0.001],
            ],
        ),
        (
            Some(0),
            &[
                [1.923, 4.331, -1.194, 0.07],
                [2.253, 4.344, -1.783, 0.055],
                [2.665, 4.191, -2.308, 0.042],
                [2.973, 4.248, -2.761, 0.029],
                [3.386, 4.395, -3.286, 0.018],
                [3.904, 4.14, -3.882, 0.001],
            ],
        ),
        (
            Some(3),
            &[
                [2.329, 3.006, -1.108, 0.093],
                [2.636, 3.376, -1.561, 0.077],
                [2.839, 3.739, -1.942, 0.062],
                [3.098, 3.873, -2.24, 0.048],
                [3.462, 3.917, -2.611, 0.035],
                [3.931, 3.758, -3.053, 0.018],
                [4.453, 3.535, -3.531, 0.001],
            ],
        ),
        (
            Some(3),
            &[
                [2.515, 2.898, -1.175, 0.062],
                [3.399, 3.057, -1.235, 0.048],
                [4.147, 2.771, -1.383, 0.029],
                [4.891, 2.516, -1.65, 0.018],
                [5.578, 2.548, -1.999, 0.001],
            ],
        ),
        (
            None,
            &[
                [-0.053, 3.025, 0.036, 0.11],
                [-0.39, 3.172, 0.388, 0.07],
                [-0.518, 3.376, 0.597, 0.048],
                [-0.805, 3.503, 0.854, 0.029],
                [-1.254, 3.567, 1.1, 0.001],
            ],
        ),
        (
            Some(2),
            &[
                [0.273, 5.478, -0.187, 0.048],
                [-0.202, 5.605, 0.381, 0.035],
                [-0.567, 5.764, 0.751, 0.024],
                [-1.036, 5.86, 1.193, 0.001],
            ],
        ),
        (
            Some(2),
            &[
                [0.289, 5.478, -0.198, 0.042],
                [0.522, 5.924, -0.478, 0.029],
                [0.781, 6.306, -0.776, 0.018],
                [0.987, 6.752, -1.039, 0.001],
            ],
        ),
        (
            None,
            &[
                [0.105, 2.643, -0.072, 0.14],
                [-0.129, 3.376, -0.639, 0.11],
                [-0.31, 3.885, -1.242, 0.07],
                [-0.442, 4.268, -2., 0.035],
                [-0.68, 4.459, -2.685, 0.001],
            ],
        ),
        (
            Some(0),
            &[
                [0.922, 3.204, -0.57, 0.093],
                [1.39, 3.631, -0.224, 0.07],
                [2.044, 3.885, 0.055, 0.042],
                [2.86, 4.076, 0.345, 0.024],
                [3.458, 4.14, 0.542, 0.001],
            ],
        ),
        (
            Some(3),
            &[
                [1.536, 2.943, -0.687, 0.085],
                [1.456, 3.376, -1.481, 0.062],
                [1.587, 3.503, -2.418, 0.035],
                [1.612, 3.631, -3.284, 0.018],
                [1.75, 3.631, -3.984, 0.001],
            ],
        ),
        (
            Some(1),
            &[
                [0.698, 4.987, -0.841, 0.048],
                [1.254, 5.096, -1.1, 0.029],
                [1.941, 5.287, -1.449, 0.018],
                [2.523, 5.605, -1.726, 0.001],
            ],
        ),
        (
            None,
            &[
                [-0.131, 3.248, 0.09, 0.085],
                [0.076, 3.885, 0.675, 0.055],
                [0.31, 4.268, 1.242, 0.035],
                [0.382, 4.713, 1.799, 0.001],
            ],
        ),
        (
            Some(1),
            &[
                [1.04, 5.299, -1.075, 0.035],
                [1.408, 5.987, -1.327, 0.018],
                [1.727, 6.242, -1.424, 0.001],
            ],
        ),
        (
            None,
            &[
                [-0.252, 3.567, 0.173, 0.134],
                [-0.556, 3.981, 0.259, 0.077],
                [-0.901, 4.268, 0.374, 0.042],
                [-1.378, 4.395, 0.58, 0.001],
            ],
        ),
    ]);
    let boughs = grown(
        &mut m,
        (Kind::Branch, "Boughs", limbs),
        &[
            ("interval", 0.33, 0.),
            ("first", 0.3, 0.),
            ("angle", 58., 0.3),
            ("length", 0.8, 0.4),
            ("gravity", -0.06, 0.6),
            ("gnarl", 34., 0.),
            ("bends", 4., 0.),
            ("zigzag", 18., 0.),
            ("radius", 0.006, 0.),
            ("radius_share", 0.32, 0.),
            ("sides", 3., 0.),
            ("detail", 0.45, 0.),
        ],
        &[
            ("texture", "cherry"),
            ("body", "sculpted"),
            ("mode", "interval"),
        ],
        &[("length", &[[0., 0.8], [0.4, 1.], [1., 0.45]])],
    );
    let g = m.generator_mut(boughs).expect("just added");
    g.change("radius", |s| {
        s.along = Curve::new([[0., 1.], [0.6, 0.55], [1., 0.08]])
    });
    m.generator_mut(boughs).expect("just added").material = Some(bark);
    let twigs = grown(
        &mut m,
        (Kind::Branch, "Twigs", boughs),
        &[
            ("interval", 0.125, 0.),
            ("first", 0.15, 0.),
            ("angle", 55., 0.4),
            ("length", 0.4, 0.3),
            ("gravity", -0.05, 0.6),
            ("gnarl", 7., 0.),
            ("bends", 1., 0.),
            ("radius", 0.005, 0.),
            ("sides", 3., 0.),
            ("detail", 0.1, 0.),
            ("pictures", 4., 0.),
            ("planes", 2., 0.),
        ],
        &[("color", "#4a2f27"), ("cards", "far"), ("mode", "interval")],
        &[],
    );
    let blossoms = grown(
        &mut m,
        (Kind::Leaf, "Blossoms", twigs),
        &[
            ("interval", 0.034, 0.),
            ("first", 0.08, 0.),
            ("angle", 58., 0.5),
            ("size", 0.175, 0.22),
            ("width", 0.98, 0.05),
            ("droop", 8., 0.8),
            ("sky", 0.35, 0.),
            ("tones", 0.08, 0.),
            ("soft", 0.6, 0.),
        ],
        &[
            ("style", "card"),
            ("texture", "blossom"),
            ("cycle", "blossom"),
            ("mode", "interval"),
        ],
        &[],
    );
    m.generator_mut(blossoms).expect("just added").material = Some(petals);
    let leaves = grown(
        &mut m,
        (Kind::Leaf, "Young leaves", twigs),
        &[
            ("count", 2., 0.),
            ("knockout", 0.72, 0.),
            ("first", 0.9, 0.),
            ("angle", 38., 0.4),
            ("size", 0.085, 0.3),
            ("width", 0.42, 0.1),
            ("droop", 5., 0.8),
            ("tones", 0.3, 0.),
        ],
        &[("texture", "toothed"), ("style", "card"), ("mode", "count")],
        &[],
    );
    m.generator_mut(leaves).expect("just added").material = Some(young);
    // After the blossoms.
    grown(
        &mut m,
        (Kind::Leaf, "Summer leaves", twigs),
        &[
            ("interval", 0.019, 0.),
            ("first", 0.05, 0.),
            ("angle", 58., 0.4),
            ("size", 0.15, 0.25),
            ("width", 0.5, 0.1),
            ("droop", 22., 0.7),
            ("tint", 0.85, 0.),
            ("tones", 0.35, 0.),
        ],
        &[
            ("texture", "toothed"),
            ("color", "#4d7434"),
            ("autumn", "#c4572b"),
            ("cycle", "late"),
            ("style", "card"),
            ("mode", "interval"),
        ],
        &[],
    );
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
