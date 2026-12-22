//! Colours of parts.
use tree_grow::chance::{salt, signed};
use tree_model::Generator;

/// The colour of a generator, and how much its parts differ.
pub struct Paint {
    color: [u8; 3],
    tones: f32,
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
        }
    }
    /// The colour of a part, in full light.
    pub fn tint(&self, key: u64) -> [u8; 4] {
        let light = 1. + 0.45 * self.tones * signed(key, salt("tone"));
        // Leaves differ in yellow more than in anything else, which is red beside green.
        let warm = 1. + 0.35 * self.tones * signed(key, salt("warm"));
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
