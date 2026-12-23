//! Colours of parts.
use tree_grow::chance::{salt, signed};
use tree_model::Generator;

/// Bright, but light and shade in a picture still have room above it.
const NEUTRAL: u8 = 225;

/// The colour of a generator, and how much its parts differ.
pub struct Paint {
    color: [u8; 3],
    tones: f32,
    /// How warm parts are, from -1 to 1, instead of what each has by chance.
    warm: Option<f32>,
    /// What was brushed on the part that comes next: a colour, and how much it covers.
    pub stain: Option<[u8; 4]>,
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
            stain: None,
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
            stain: None,
        }
    }
    /// For a picture that many parts show, which should not have the luck of one of them.
    pub fn typical(&mut self, warm: f32) {
        self.warm = Some(warm);
    }
    /// For a picture that gets its colour from [`Paint::dye`].
    pub fn neutral(&mut self) {
        self.typical(0.);
        self.color = [NEUTRAL; 3];
    }
    /// Its own colour, with what was brushed over it.
    fn covered(&self) -> [f32; 3] {
        let own = self.color.map(f32::from);
        match self.stain {
            Some([r, g, b, cover]) => {
                let (new, much) = ([r, g, b].map(f32::from), f32::from(cover) / 255.);
                std::array::from_fn(|i| own[i] + (new[i] - own[i]) * much)
            }
            None => own,
        }
    }
    /// What gives a neutral picture the colour of a part.
    pub fn dye(&self, key: u64) -> [u8; 4] {
        let light = self.shade(key)[0];
        let [r, g, b] = self
            .covered()
            .map(|v| (v / f32::from(NEUTRAL) * f32::from(light)).min(255.) as u8);
        [r, g, b, 255]
    }
    /// The colour of a part, in full light.
    pub fn tint(&self, key: u64) -> [u8; 4] {
        let chance = |name| signed(key, salt(name));
        // Cards bring how bright each is, see `shade`.
        let tone = self.warm.map_or_else(|| chance("tone"), |_| 0.);
        let light = 1. + 0.45 * self.tones * tone;
        // Leaves differ in yellow more than in anything else, which is red beside green.
        let warm = 1. + 0.35 * self.tones * self.warm.unwrap_or_else(|| chance("warm"));
        let [r, g, b] = self.covered();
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
    /// The wood inside, where a branch is broken. It greys with the bark of a dead tree.
    pub fn wood(&self) -> [u8; 4] {
        let own = self.covered();
        let [r, g, b] = [186., 150., 104.];
        let mix = |fresh: f32, own: f32| (fresh + (own - fresh) * 0.4) as u8;
        [mix(r, own[0]), mix(g, own[1]), mix(b, own[2]), 255]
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
