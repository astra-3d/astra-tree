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
pub const EXAMPLES: [Example; 4] = [
    Example {
        name: "Oak",
        about: "A wide crown on a short trunk with a flared foot.",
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
];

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

fn oak() -> Model {
    use Kind::{Branch, Leaf};
    let mut m = Model::new("Oak");
    let root = m.root();
    let trunk = part(
        &mut m,
        (Branch, "Trunk", root),
        "count",
        &[
            ("angle", 3., 0.),
            ("length", 8.5, 0.1),
            ("radius", 0.42, 0.),
            ("gnarl", 22., 0.),
            ("gravity", -0.12, 0.),
            ("flare", 0.75, 0.),
            ("flare_height", 0.45, 0.),
            ("ridges", 0.35, 0.),
            ("sides", 24., 0.),
        ],
        &[],
    );
    let boughs = part(
        &mut m,
        (Branch, "Boughs", trunk),
        "count",
        &[
            ("count", 15., 0.),
            ("first", 0.26, 0.),
            ("angle", 62., 0.2),
            ("length", 6., 0.2),
            ("gravity", -0.16, 0.5),
            ("gnarl", 34., 0.2),
            ("bends", 5., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.55, 0.),
            ("sides", 12., 0.),
        ],
        &[
            ("length", &[[0., 0.85], [0.3, 1.], [1., 0.42]]),
            ("angle", &[[0., 1.], [1., 0.45]]),
        ],
    );
    let branches = part(
        &mut m,
        (Branch, "Branches", boughs),
        "interval",
        &[
            ("interval", 0.42, 0.),
            ("first", 0.18, 0.),
            ("angle", 52., 0.25),
            ("length", 2.1, 0.3),
            ("gravity", -0.12, 0.6),
            ("gnarl", 38., 0.),
            ("radius", 0., 0.),
            ("radius_share", 0.55, 0.),
            ("sides", 7., 0.),
        ],
        &[("length", &[[0., 0.8], [0.35, 1.], [1., 0.4]])],
    );
    let twigs = part(
        &mut m,
        (Branch, "Twigs", branches),
        "interval",
        &[
            ("interval", 0.2, 0.),
            ("first", 0.2, 0.),
            ("angle", 48., 0.3),
            ("length", 0.6, 0.35),
            ("gnarl", 30., 0.),
            ("radius", 0.006, 0.),
            ("sides", 4., 0.),
        ],
        &[],
    );
    part(
        &mut m,
        (Leaf, "Leaves", twigs),
        "interval",
        &[
            ("interval", 0.055, 0.),
            ("first", 0.15, 0.),
            ("angle", 58., 0.25),
            ("size", 0.13, 0.25),
            ("width", 0.62, 0.15),
            ("sky", 0.55, 0.),
            ("droop", 18., 0.8),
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
            ("interval", 0.34, 0.),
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
            ("interval", 0.17, 0.),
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
    part(
        &mut m,
        (Leaf, "Leaves", twigs),
        "interval",
        &[
            ("interval", 0.06, 0.),
            ("first", 0.1, 0.),
            ("angle", 60., 0.3),
            ("size", 0.065, 0.2),
            ("width", 0.75, 0.1),
            ("sky", 0.25, 0.),
            ("droop", 30., 0.6),
        ],
        &[],
    );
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
            ("interval", 0.13, 0.),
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
    part(
        &mut m,
        (Leaf, "Needles", twigs),
        "interval",
        &[
            ("interval", 0.028, 0.),
            ("together", 3., 0.),
            ("angle", 50., 0.2),
            ("size", 0.055, 0.2),
            ("width", 0.16, 0.),
            ("fold", 0., 0.),
            ("droop", 0., 0.),
            ("sky", 0.2, 0.),
            ("stalk", 0., 0.),
        ],
        &[],
    );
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
    part(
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
