//! Colours of parts.
use tree_grow::chance::{salt, signed};
use tree_model::Generator;

/// The colour of a generator, and how much its parts differ.
pub struct Paint {
    color: [u8; 3],
    tones: f32,
    /// How warm parts are, from -1 to 1, instead of what each has by chance.
    warm: Option<f32>,
}
impl Paint {
    pub fn new(g: &Generator) -> Self {
        Self::of(g, "color")
    }
    /// In the colour that a picture of its material has.
    pub fn worn(g: &Generator, mean: [u8; 3]) -> Self {
        Self {
            color: mean,
            tones: g.number("tones"),
            warm: None,
        }
    }
    /// With another of its colours.
    pub fn of(g: &Generator, key: &str) -> Self {
        let own = g.color(key);
        // A photo brings its own colour, and as much of ours as someone wants.
        let color = match g.texture() {
            Some(t) => {
                let tint = g.number("tint");
                [0, 1, 2].map(|i| {
                    let (from, to) = (f32::from(t.mean[i]), f32::from(own[i]));
                    (from + (to - from) * tint).round() as u8
                })
            }
            None => own,
        };
        Self {
            color,
            tones: g.number("tones"),
            warm: None,
        }
    }
    /// For a picture that many parts show, which should not have the luck of one of them.
    pub fn typical(&mut self, warm: f32) {
        self.warm = Some(warm);
    }
    /// The colour of a part, in full light.
    pub fn tint(&self, key: u64) -> [u8; 4] {
        let chance = |name| signed(key, salt(name));
        // Cards bring how bright each is, see `shade`.
        let tone = self.warm.map_or_else(|| chance("tone"), |_| 0.);
        let light = 1. + 0.45 * self.tones * tone;
        // Leaves differ in yellow more than in anything else, which is red beside green.
        let warm = 1. + 0.35 * self.tones * self.warm.unwrap_or_else(|| chance("warm"));
        let [r, g, b] = self.color.map(f32::from);
        let byte = |v: f32| v.clamp(0., 255.) as u8;
        [
            byte(r * light * warm),
            byte(g * light),
            byte(b * light / warm),
            255,
        ]
    }
    /// The same for something that brings its own colours in a picture.
    pub fn shade(&self, key: u64) -> [u8; 4] {
        let light = 255. * (1. - 0.3 * self.tones * (1. + signed(key, salt("tone"))) * 0.5);
        [light as u8, light as u8, light as u8, 255]
    }
    /// Fresh wood, where a branch is broken.
    pub fn wood(&self) -> [u8; 4] {
        [201, 169, 122, 255]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_model::{Kind, Model};

    /// Otherwise the crown takes the tint of whichever leaf was in the picture.
    #[test]
    fn typical_leaves_have_no_luck() {
        let mut m = Model::new("");
        let twig = m.add(Kind::Branch, "", m.root()).unwrap();
        let id = m.add(Kind::Leaf, "", twig).unwrap();
        let g = m.generator_mut(id).unwrap();
        g.set_choice("color", "#787878");
        g.set_number("tones", 1.);
        let mut paint = Paint::new(m.generator(id).unwrap());
        assert_ne!(paint.tint(1), paint.tint(2));
        paint.typical(0.);
        assert_eq!(paint.tint(1), [120, 120, 120, 255]);
        assert_eq!(paint.tint(2), [120, 120, 120, 255]);
        paint.typical(1.);
        let [r, _, b, _] = paint.tint(1);
        assert!(r > b);
    }
}
