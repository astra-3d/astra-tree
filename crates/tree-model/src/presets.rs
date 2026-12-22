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
    mode: &'static str,
    numbers: &'static [(&'static str, f32, f32)],
    across: &'static [(&'static str, &'static [[f32; 2]])],
}
impl Preset {
    /// Gives a new generator these settings.
    pub fn apply(&self, g: &mut Generator) {
        g.set_choice("mode", self.mode);
        for &(key, value, variance) in self.numbers {
            g.set_number(key, value);
            g.change(key, |s| s.variance = Some(variance));
        }
        for &(key, points) in self.across {
            g.change(key, |s| s.across = Curve::new(points));
        }
    }
}

/// All presets, from the ground up. Numbers are a key, a value and a variance.
pub const PRESETS: [Preset; 7] = [
    Preset {
        name: "Trunk",
        about: "One upright stem with a flared foot.",
        kind: Kind::Branch,
        mode: "count",
        numbers: &[
            ("angle", 2., 0.),
            ("length", 9., 0.1),
            ("radius", 0.25, 0.),
            ("gravity", -0.1, 0.),
            ("flare", 0.5, 0.),
            ("sides", 16., 0.),
        ],
        across: &[],
    },
    Preset {
        name: "Roots",
        about: "Run from the foot of a trunk along the ground.",
        kind: Kind::Branch,
        mode: "count",
        numbers: &[
            ("count", 6., 0.),
            ("last", 0.02, 0.),
            ("angle", 98., 0.06),
            ("length", 1.4, 0.3),
            ("gravity", 0.12, 0.4),
            ("gnarl", 34., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.38, 0.),
        ],
        across: &[],
    },
    Preset {
        name: "Boughs",
        about: "The large branches that form the crown.",
        kind: Kind::Branch,
        mode: "count",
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
    },
    Preset {
        name: "Whorls",
        about: "Rings of boughs, as conifers have them.",
        kind: Kind::Branch,
        mode: "interval",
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
    },
    Preset {
        name: "Twigs",
        about: "Thin branches at even distances, for leaves to sit on.",
        kind: Kind::Branch,
        mode: "interval",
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
    },
    Preset {
        name: "Leaves",
        about: "One leaf after the other in a spiral.",
        kind: Kind::Leaf,
        mode: "interval",
        numbers: &[
            ("interval", 0.06, 0.),
            ("first", 0.15, 0.),
            ("angle", 58., 0.25),
            ("size", 0.11, 0.25),
        ],
        across: &[],
    },
    Preset {
        name: "Needles",
        about: "Narrow leaves in dense rows.",
        kind: Kind::Leaf,
        mode: "interval",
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
            assert_eq!(g.choice("mode"), preset.mode);
            for &(key, value, variance) in preset.numbers {
                assert_eq!(g.number(key), value, "{key} of {}", preset.name);
                assert_eq!(g.variance(key), variance, "{key} of {}", preset.name);
            }
            for (key, _) in preset.across {
                assert!(g.across(key).is_some(), "{key} of {}", preset.name);
            }
        }
    }
}
