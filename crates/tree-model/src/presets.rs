//! What the library offers: kinds of generators with settings that make sense for a purpose.

use crate::{Curve, Generator, Kind};

/// A generator to start from.
pub struct Preset {
    /// Its name, which the new generator gets too.
    pub name: &'static str,
    /// What it is for.
    pub about: &'static str,
    /// What it makes.
    pub kind: Kind,
    choices: &'static [(&'static str, &'static str)],
    numbers: &'static [(&'static str, f32, f32)],
    across: Curves,
    along: Curves,
}
type Curves = &'static [(&'static str, &'static [[f32; 2]])];
impl Preset {
    /// Gives a new generator these settings.
    pub fn apply(&self, g: &mut Generator) {
        for &(key, name) in self.choices {
            g.set_choice(key, name);
        }
        for &(key, value, variance) in self.numbers {
            g.set_number(key, value);
            g.change(key, |s| s.variance = Some(variance));
        }
        for &(key, points) in self.across {
            g.change(key, |s| s.across = Curve::new(points));
        }
        for &(key, points) in self.along {
            g.change(key, |s| s.along = Curve::new(points));
        }
    }
}

/// The preset with this name.
pub fn preset(name: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.name == name)
}

/// All presets, from the ground up. Numbers are a key, a value and a variance.
pub const PRESETS: [Preset; 49] = [
    Preset {
        name: "Trunk",
        about: "One upright stem with a flared foot.",
        kind: Kind::Branch,
        choices: &[("mode", "count")],
        numbers: &[
            ("angle", 2., 0.),
            ("length", 9., 0.1),
            ("radius", 0.25, 0.),
            ("gravity", -0.1, 0.),
            ("flare", 0.5, 0.),
            ("sides", 16., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Rough trunk",
        about: "Deep furrows from a photo of old bark.",
        kind: Kind::Branch,
        choices: &[("mode", "count"), ("texture", "furrowed")],
        numbers: &[
            ("angle", 3.0, 0.0),
            ("length", 8.0, 0.1),
            ("radius", 0.4, 0.0),
            ("gnarl", 20.0, 0.0),
            ("flare", 0.7, 0.0),
            ("ridges", 0.3, 0.0),
            ("sides", 24.0, 0.0),
            ("tiling", 2.0, 0.0),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Pale trunk",
        about: "Slender, with light bark that peels, from a photo.",
        kind: Kind::Branch,
        choices: &[("mode", "count"), ("texture", "patchy")],
        numbers: &[
            ("angle", 2.0, 0.0),
            ("length", 12.0, 0.1),
            ("radius", 0.18, 0.0),
            ("gravity", -0.15, 0.0),
            ("flare", 0.4, 0.0),
            ("sides", 16.0, 0.0),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Roots",
        about: "Run from the foot of a trunk along the ground.",
        kind: Kind::Branch,
        choices: &[("mode", "count")],
        numbers: &[
            ("count", 6., 0.),
            ("first", 0.01, 0.),
            ("last", 0.04, 0.),
            ("angle", 99., 0.03),
            ("length", 1.8, 0.25),
            ("gravity", 0.2, 0.3),
            ("gnarl", 11., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.38, 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Boughs",
        about: "The large branches that form the crown.",
        kind: Kind::Branch,
        choices: &[("mode", "count")],
        numbers: &[
            ("count", 14., 0.),
            ("first", 0.28, 0.),
            ("angle", 58., 0.2),
            ("length", 4., 0.2),
            ("gravity", -0.12, 0.5),
            ("gnarl", 28., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.5, 0.),
        ],
        across: &[("length", &[[0., 0.85], [0.3, 1.], [1., 0.4]])],
        along: &[],
    },
    Preset {
        name: "Whorls",
        about: "Rings of boughs, as conifers have them.",
        kind: Kind::Branch,
        choices: &[("mode", "interval")],
        numbers: &[
            ("interval", 0.4, 0.),
            ("together", 5., 0.),
            ("spiral", 31., 0.),
            ("first", 0.1, 0.),
            ("angle", 88., 0.08),
            ("length", 2.5, 0.15),
            ("gnarl", 10., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.3, 0.),
            ("sides", 5., 0.),
        ],
        across: &[("length", &[[0., 1.], [1., 0.1]])],
        along: &[],
    },
    Preset {
        name: "Twigs",
        about: "Thin branches at even distances, for leaves to sit on.",
        kind: Kind::Branch,
        choices: &[("mode", "interval")],
        numbers: &[
            ("interval", 0.25, 0.),
            ("first", 0.2, 0.),
            ("angle", 48., 0.3),
            ("length", 0.7, 0.3),
            ("gnarl", 26., 0.),
            ("radius", 0.007, 0.),
            ("sides", 4., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Fork",
        about: "The parent divides into two, and those again.",
        kind: Kind::Branch,
        choices: &[("mode", "tip")],
        numbers: &[
            ("count", 2., 0.),
            ("repeat", 3., 0.),
            ("shrink", 0.8, 0.),
            ("angle", 26., 0.3),
            ("length", 1.8, 0.25),
            ("radius", 0., 0.),
            ("radius_share", 0.75, 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Twig cards",
        about: "Twigs that become pictures at a distance, for games.",
        kind: Kind::Branch,
        choices: &[("mode", "interval"), ("cards", "far")],
        numbers: &[
            ("interval", 0.25, 0.),
            ("first", 0.2, 0.),
            ("angle", 48., 0.3),
            ("length", 0.8, 0.3),
            ("gnarl", 26., 0.),
            ("radius", 0.007, 0.),
            ("sides", 4., 0.),
            ("pictures", 4., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Fiddlehead",
        about: "Young fern leaves, rolled up at the tip.",
        kind: Kind::Branch,
        choices: &[("mode", "count")],
        numbers: &[
            ("count", 7., 0.),
            ("angle", 18., 0.5),
            ("length", 0.6, 0.25),
            ("radius", 0.008, 0.),
            ("curl", 620., 0.2),
            ("gnarl", 6., 0.),
        ],
        across: &[],
        along: &[("curl", &[[0., 0.], [0.45, 0.1], [1., 1.]])],
    },
    Preset {
        name: "Stalks",
        about: "Bending stalks from one place, for grass and palms.",
        kind: Kind::Branch,
        choices: &[("mode", "count")],
        numbers: &[
            ("count", 24., 0.),
            ("angle", 24., 0.7),
            ("length", 0.7, 0.35),
            ("gravity", 0.35, 0.5),
            ("gnarl", 8., 0.),
            ("radius", 0.002, 0.),
            ("sides", 3., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Climber",
        about: "Winds up its parent.",
        kind: Kind::Vine,
        choices: &[],
        numbers: &[
            ("count", 2., 0.),
            ("turns", 3., 0.3),
            ("last", 0.7, 0.3),
            ("wander", 0.8, 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Lianas",
        about: "Hang loosely around a trunk.",
        kind: Kind::Vine,
        choices: &[],
        numbers: &[
            ("count", 4., 0.),
            ("turns", 0.8, 0.6),
            ("lift", 0.25, 0.),
            ("radius", 0.02, 0.4),
            ("wander", 1.2, 0.),
        ],
        across: &[],
        along: &[("lift", &[[0., 0.], [0.5, 1.], [1., 0.]])],
    },
    Preset {
        name: "Blade",
        about: "One blade of grass along every stalk.",
        kind: Kind::Frond,
        choices: &[],
        numbers: &[("width", 0.014, 0.2), ("fold", 25., 0.), ("across", 1., 0.)],
        across: &[],
        along: &[("width", &[[0., 0.7], [0.3, 1.], [1., 0.02]])],
    },
    Preset {
        name: "Palm frond",
        about: "Many narrow leaflets on both sides.",
        kind: Kind::Frond,
        choices: &[],
        numbers: &[
            ("start", 0.18, 0.),
            ("width", 0.9, 0.1),
            ("fold", 22., 0.),
            ("curl_in", -50., 0.),
            ("cuts", 34., 0.),
            ("across", 4., 0.),
        ],
        across: &[],
        along: &[("width", &[[0., 0.35], [0.35, 1.], [1., 0.25]])],
    },
    Preset {
        name: "Banana leaf",
        about: "A broad blade that hangs over.",
        kind: Kind::Frond,
        choices: &[],
        numbers: &[
            ("start", 0.2, 0.),
            ("width", 0.5, 0.1),
            ("fold", 28., 0.),
            ("curl_in", -70., 0.),
            ("across", 4., 0.),
        ],
        across: &[],
        along: &[("width", &[[0., 0.2], [0.2, 0.9], [0.6, 1.], [1., 0.05]])],
    },
    Preset {
        name: "Leaves",
        about: "One leaf after the other in a spiral.",
        kind: Kind::Leaf,
        choices: &[("mode", "interval")],
        numbers: &[
            ("interval", 0.06, 0.),
            ("first", 0.15, 0.),
            ("angle", 58., 0.25),
            ("size", 0.11, 0.25),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Oak leaves",
        about: "Photos of oak leaves, one after the other.",
        kind: Kind::Leaf,
        choices: &[("mode", "interval"), ("texture", "oak"), ("outline", "oak")],
        numbers: &[
            ("interval", 0.06, 0.0),
            ("first", 0.15, 0.0),
            ("angle", 58.0, 0.25),
            ("size", 0.13, 0.25),
            ("width", 0.65, 0.1),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Ivy leaves",
        about: "Photos of ivy that turn to the light.",
        kind: Kind::Leaf,
        choices: &[
            ("mode", "interval"),
            ("texture", "ivy"),
            ("outline", "maple"),
        ],
        numbers: &[
            ("interval", 0.07, 0.0),
            ("first", 0.15, 0.0),
            ("angle", 58.0, 0.25),
            ("size", 0.08, 0.25),
            ("width", 0.95, 0.1),
            ("sky", 0.4, 0.0),
            ("droop", 35.0, 0.5),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Broad leaves",
        about: "Photos of round leaves, for most trees and shrubs.",
        kind: Kind::Leaf,
        choices: &[("mode", "interval"), ("texture", "round")],
        numbers: &[
            ("interval", 0.055, 0.0),
            ("first", 0.15, 0.0),
            ("angle", 58.0, 0.25),
            ("size", 0.09, 0.25),
            ("width", 0.75, 0.1),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Needle sprays",
        about: "Photos of whole green sprays, far fewer triangles than needles.",
        kind: Kind::Leaf,
        choices: &[("mode", "interval"), ("texture", "spray")],
        numbers: &[
            ("interval", 0.05, 0.0),
            ("together", 2.0, 0.0),
            ("angle", 50.0, 0.2),
            ("size", 0.16, 0.2),
            ("width", 0.4, 0.0),
            ("droop", 20.0, 0.5),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Needles",
        about: "Narrow leaves in dense rows.",
        kind: Kind::Leaf,
        choices: &[("mode", "interval")],
        numbers: &[
            ("interval", 0.03, 0.),
            ("together", 3., 0.),
            ("angle", 50., 0.2),
            ("size", 0.05, 0.2),
            ("width", 0.14, 0.),
            ("fold", 0., 0.),
            ("droop", 0., 0.),
            ("stalk", 0., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Maple leaves",
        about: "Opposite pairs of lobed leaves.",
        kind: Kind::Leaf,
        choices: &[("mode", "interval"), ("outline", "maple")],
        numbers: &[
            ("interval", 0.09, 0.),
            ("together", 2., 0.),
            ("spiral", 90., 0.),
            ("first", 0.15, 0.),
            ("angle", 62., 0.2),
            ("size", 0.13, 0.25),
            ("width", 1., 0.),
            ("droop", 25., 0.6),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Leaf cards",
        about: "One flat picture per leaf, for games.",
        kind: Kind::Leaf,
        choices: &[("mode", "interval"), ("style", "card")],
        numbers: &[
            ("interval", 0.06, 0.),
            ("first", 0.15, 0.),
            ("angle", 58., 0.25),
            ("size", 0.14, 0.25),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Petals",
        about: "A flower at the tip of every twig.",
        kind: Kind::Leaf,
        choices: &[("mode", "tip"), ("outline", "drop")],
        numbers: &[
            ("count", 6., 0.),
            ("angle", 70., 0.1),
            ("size", 0.05, 0.1),
            ("width", 0.7, 0.),
            ("fold", 10., 0.),
            ("droop", -30., 0.),
            ("sky", 0., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Leaf cloud",
        about: "A soft mass of leaves, for stylized trees.",
        kind: Kind::Blob,
        choices: &[("mode", "tip")],
        numbers: &[
            ("size", 1.6, 0.25),
            ("height", 0.75, 0.2),
            ("lumps", 0.25, 0.),
            ("sink", 0.5, 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Crown",
        about: "One chunky shape around a trunk and its boughs, light above and dark below.",
        kind: Kind::Canopy,
        choices: &[],
        numbers: &[("start", 0.45, 0.), ("size", 0.8, 0.)],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Bough crowns",
        about: "A flat-bottomed cushion on every bough.",
        kind: Kind::Canopy,
        choices: &[],
        numbers: &[
            ("start", 0.4, 0.),
            ("size", 0.55, 0.25),
            ("flat", 0.7, 0.),
            ("taper", -0.3, 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Leaf plates",
        about: "Flat layers over the ends of boughs, as in old cedars and bonsai.",
        kind: Kind::Canopy,
        choices: &[("color", "#9cc52e"), ("under", "#2f5a1f")],
        numbers: &[
            ("start", 0.5, 0.),
            ("size", 0.45, 0.25),
            ("flat", 0.8, 0.),
            ("plate", 0.75, 0.),
            ("lumps", 0.7, 0.),
            ("lump_size", 0.8, 0.),
            ("facet", 0.35, 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Pointed crown",
        about: "Narrows to a tip around a bare trunk, for a chunky conifer.",
        kind: Kind::Canopy,
        choices: &[("color", "#6fa354"), ("under", "#264f3d")],
        numbers: &[
            ("start", 0.2, 0.),
            ("size", 1.2, 0.),
            ("taper", 0.9, 0.),
            ("flat", 0.8, 0.),
            ("lump_size", 0.8, 0.),
            ("facet", 0.35, 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Cone tiers",
        about: "Stacked cones, for a stylized conifer.",
        kind: Kind::Blob,
        choices: &[("mode", "count"), ("form", "cone")],
        numbers: &[
            ("count", 5., 0.),
            ("spread", 0., 0.),
            ("first", 0.15, 0.),
            ("size", 2.4, 0.),
            ("height", 0.7, 0.),
            ("lumps", 0.08, 0.),
            ("sink", 0., 0.),
        ],
        across: &[("size", &[[0., 1.], [1., 0.35]])],
        along: &[],
    },
    Preset {
        name: "Fruit",
        about: "Round fruit that hangs from twigs.",
        kind: Kind::Blob,
        choices: &[("mode", "count")],
        numbers: &[
            ("count", 1., 0.),
            ("first", 0.4, 0.),
            ("knockout", 0.6, 0.),
            ("size", 0.07, 0.15),
            ("height", 0.95, 0.),
            ("lumps", 0.04, 0.),
            ("sink", 1., 0.),
            ("soft", 0., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Torn end",
        about: "Splintered wood where a branch broke off.",
        kind: Kind::Cap,
        choices: &[],
        numbers: &[
            ("rim_height", 0.2, 0.),
            ("depth", 0.4, 0.),
            ("splinters", 0.9, 0.),
            ("rings", 6., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Sawn end",
        about: "A clean cut with a rim of bark.",
        kind: Kind::Cap,
        choices: &[("ends", "all")],
        numbers: &[
            ("rim", 0.08, 0.),
            ("rim_height", 0.03, 0.),
            ("depth", 0., 0.),
            ("splinters", 0., 0.),
            ("rings", 1., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Hollow end",
        about: "A rotten stump that is empty inside.",
        kind: Kind::Cap,
        choices: &[],
        numbers: &[
            ("rim", 0.25, 0.),
            ("rim_height", 0.15, 0.),
            ("depth", -1.6, 0.),
            ("splinters", 0.25, 0.),
            ("rings", 7., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Burls",
        about: "Round swellings in the bark.",
        kind: Kind::Knot,
        choices: &[],
        numbers: &[
            ("count", 7., 0.),
            ("size", 0.1, 0.5),
            ("size_share", 0.9, 0.),
            ("rise", 0.3, 0.),
            ("lumps", 0.5, 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Branch scars",
        about: "Rings where lower branches fell off.",
        kind: Kind::Knot,
        choices: &[("form", "scar")],
        numbers: &[
            ("count", 6., 0.),
            ("last", 0.6, 0.),
            ("size", 0.12, 0.3),
            ("size_share", 0.25, 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Tree hollow",
        about: "A dark hole that an animal could live in.",
        kind: Kind::Knot,
        choices: &[("form", "hollow")],
        numbers: &[
            ("first", 0.35, 0.),
            ("last", 0.35, 0.),
            ("size", 0.05, 0.),
            ("size_share", 1., 0.),
            ("stretch", 1.6, 0.),
            ("rise", 0.2, 0.),
            ("rings", 8., 0.),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Moss",
        about: "Soft patches on the north side of the bark.",
        kind: Kind::Shell,
        choices: &[("side", "north"), ("texture", "moss")],
        numbers: &[
            ("cover", 0.6, 0.0),
            ("end", 0.6, 0.3),
            ("thickness", 0.02, 0.0),
            ("patch", 0.2, 0.0),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Snow",
        about: "Lies on everything that points up.",
        kind: Kind::Shell,
        choices: &[("side", "above"), ("color", "#eef3f8")],
        numbers: &[
            ("cover", 0.62, 0.0),
            ("thickness", 0.05, 0.0),
            ("patch", 0.35, 0.0),
            ("lumps", 0.2, 0.0),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Lichen",
        about: "Thin pale spots all around.",
        kind: Kind::Shell,
        choices: &[("color", "#a9b39a")],
        numbers: &[
            ("cover", 0.36, 0.0),
            ("thickness", 0.006, 0.0),
            ("patch", 0.09, 0.0),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Shelf mushrooms",
        about: "Level half discs, in rows up the trunk.",
        kind: Kind::Fin,
        choices: &[],
        numbers: &[
            ("count", 9.0, 0.0),
            ("first", 0.1, 0.0),
            ("last", 0.6, 0.0),
            ("spiral", 24.0, 0.6),
            ("size", 0.1, 0.5),
            ("size_share", 0.35, 0.0),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Peeling bark",
        about: "Strips that come off and roll up.",
        kind: Kind::Fin,
        choices: &[
            ("form", "strip"),
            ("color", "#8a7058"),
            ("under", "#c99a6c"),
        ],
        numbers: &[
            ("count", 26.0, 0.0),
            ("size", 0.05, 0.4),
            ("size_share", 0.3, 0.0),
            ("stretch", 2.4, 0.5),
            ("peel", 22.0, 0.0),
            ("curl_in", 70.0, 0.0),
            ("thickness", 0.06, 0.0),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Scatter area",
        about: "A disc on the ground for grass, fallen leaves or stones.",
        kind: Kind::Zone,
        choices: &[],
        numbers: &[("radius", 2.5, 0.0), ("scatter", 1.0, 0.0)],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Flower head",
        about: "A small dome on a tip, for petals and seeds.",
        kind: Kind::Zone,
        choices: &[],
        numbers: &[
            ("first", 1.0, 0.0),
            ("last", 1.0, 0.0),
            ("radius", 0.04, 0.1),
            ("dome", 0.35, 0.0),
            ("scatter", 0.0, 0.0),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Fallen leaves",
        about: "Leaves that lie flat. Put them on an area.",
        kind: Kind::Leaf,
        choices: &[("mode", "interval")],
        numbers: &[("interval", 0.12, 0.0), ("angle", 86.0, 0.08)],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Reference",
        about: "Repeats another part of the tree on this parent.",
        kind: Kind::Reference,
        choices: &[],
        numbers: &[],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Own mesh",
        about: "Your own model from an OBJ file, on every place.",
        kind: Kind::Mesh,
        choices: &[],
        numbers: &[
            ("count", 12.0, 0.0),
            ("angle", 60.0, 0.3),
            ("size", 0.1, 0.2),
        ],
        across: &[],
        along: &[],
    },
    Preset {
        name: "Facing cards",
        about: "Twigs with leaves as pictures that turn to the viewer.",
        kind: Kind::Branch,
        choices: &[("cards", "always"), ("faces", "viewer")],
        numbers: &[
            ("count", 14.0, 0.2),
            ("first", 0.2, 0.0),
            ("length", 0.8, 0.25),
            ("radius", 0.0, 0.0),
            ("radius_share", 0.35, 0.0),
            ("angle", 55.0, 0.2),
            ("pictures", 4.0, 0.0),
        ],
        across: &[],
        along: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Model;

    /// Misspelt keys and values out of range would be dropped silently.
    #[test]
    fn presets_say_what_they_mean() {
        for preset in &PRESETS {
            let mut m = Model::new("");
            let mut on = m.root();
            if !preset.kind.grows_on(Kind::Tree) {
                on = m.add(Kind::Branch, "", on).unwrap();
            }
            let id = m.add(preset.kind, preset.name, on).unwrap();
            let g = m.generator_mut(id).unwrap();
            preset.apply(g);
            for (key, name) in preset.choices {
                assert_eq!(g.choice(key), *name, "{key} of {}", preset.name);
            }
            for &(key, value, variance) in preset.numbers {
                assert_eq!(g.number(key), value, "{key} of {}", preset.name);
                assert_eq!(g.variance(key), variance, "{key} of {}", preset.name);
            }
            for (key, points) in preset.along {
                assert_eq!(g.along(key).points(), *points, "{key} of {}", preset.name);
            }
            for (key, _) in preset.across {
                assert!(g.across(key).is_some(), "{key} of {}", preset.name);
            }
        }
    }
}
