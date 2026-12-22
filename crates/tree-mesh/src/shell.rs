//! Shells: moss, snow and lichen, which cover a part of the bark.
use crate::noise::noise;
use crate::skin::{Skin, sheet};
use crate::{Mesh, Quality, Vertex};
use std::f32::consts::TAU;
use tree_grow::chance::{child, salt};
use tree_grow::{Part, Vec3};
use tree_model::{Curve, Generator};

/// Where a shell has more triangles than this, it gets coarser.
const MOST: (usize, usize) = (600, 128);

/// The least value of a mask.
const BARE: f32 = -4.;

/// What shells of a generator are made of.
pub struct ShellMaker {
    thickness: f32,
    along: Curve,
    cover: f32,
    /// The side it prefers.
    towards: Option<Vec3>,
    pub patch: f32,
    /// Moss, and not snow or lichen in one colour.
    grows: bool,
    lumps: f32,
    /// How long edges may be.
    grain: f32,
}
impl ShellMaker {
    pub fn new(g: &Generator, quality: Quality) -> Self {
        let patch = g.number("patch");
        Self {
            thickness: g.number("thickness"),
            along: g.along("thickness"),
            cover: g.number("cover"),
            towards: match g.choice("side") {
                "above" => Some(Vec3::Y),
                "below" => Some(-Vec3::Y),
                "north" => Some(-Vec3::Z),
                _ => None,
            },
            patch,
            grows: g.texture().is_some(),
            lumps: g.number("lumps"),
            grain: patch * 0.4 / (g.number("detail") * quality.sides()),
        }
    }

    /// How far it stands off the bark.
    pub fn thickness(&self) -> f32 {
        self.thickness
    }
    /// How far inside the cover a place with this direction is: 1 and more is fully covered,
    /// and less than 0 is bare.
    /// `inside` is how far it is from the ends of the shell, in patches.
    pub fn mask(&self, key: u64, at: Vec3, out: Vec3, inside: f32) -> f32 {
        let place = at / self.patch + Vec3::splat(512.);
        let small = noise(key, place * 2.7 + Vec3::splat(64.));
        let chance = (0.5 + 0.8 * noise(key, place) + 0.35 * small).clamp(0., 1.);
        let score = match self.towards {
            // Snow lies evenly; what grows does so in patches.
            Some(side) => {
                let even = if side.y > 0.5 && !self.grows {
                    0.8
                } else {
                    0.5
                };
                even * out.dot(side).max(0.) + (1. - even) * chance
            }
            None => chance,
        };
        // It thins out towards its ends, where only the best places are left.
        let score = score - 0.6 * (1. - inside).max(0.);
        // Everything at 1 and nothing at 0, with soft edges between.
        let limit = 1. - 1.2 * self.cover;
        if self.cover == 0. {
            BARE
        } else {
            ((score - limit) / 0.18).max(BARE)
        }
    }

    pub fn add(
        &self,
        out: &mut Mesh,
        part: &Part,
        [start, end]: [f32; 2],
        skin: &Skin,
        color: [u8; 4],
    ) {
        // Corners stand over those of the bark, with others between, or bark would show
        // through where its edges are.
        let mut places = vec![start];
        let inside = skin.rings.iter().map(|r| r.0);
        for next in inside.filter(|p| (start..end).contains(p)).chain([end]) {
            let from = places[places.len() - 1];
            let steps = ((next - from) * skin.length / self.grain).ceil() as usize;
            let steps = steps.clamp(1, MOST.0 / skin.rings.len().min(MOST.0));
            if next > from {
                places.extend((1..=steps).map(|i| from + (next - from) * i as f32 / steps as f32));
            }
        }
        if places.len() < 2 {
            return;
        }
        let widest = (skin.rings.iter()).fold(0_f32, |w, r| w.max(r.1.radius));
        let split = (TAU * widest / self.grain / skin.sides as f32).ceil() as usize;
        let columns = skin.sides * split.clamp(1, (MOST.1 / skin.sides).max(1));
        let key = child(part.key, salt("patch"));
        let rough = child(part.key, salt("lumps"));
        let last = places.len() - 1;
        let mut masks = Vec::with_capacity(places.len() * (columns + 1));
        let mut rows = Vec::with_capacity(places.len());
        for (r, &place) in places.iter().enumerate() {
            let t = (place - start) / (end - start);
            let thick = self.thickness * self.along.at(t);
            let row = (0..=columns).map(|c| {
                let turn = (c % columns) as f32 / columns as f32 * TAU;
                let on = skin.at(place, turn);
                let mask = if r == 0 || r == last {
                    BARE
                } else {
                    // The ends of the branch itself are no ends of what grows on it.
                    let from = |bare: bool, gap: f32| if bare { gap } else { 1. };
                    let inside = from(start > 0., place - start).min(from(end < 1., end - place));
                    let patches = inside * skin.length / self.patch;
                    self.mask(key, on.position, on.out, patches / 2.)
                };
                let small = on.position * (3. / self.patch) + Vec3::splat(512.);
                let lump = 1. + self.lumps * noise(rough, small);
                // Outside of the cover it goes on under the bark, ever deeper, so that its edge is
                // a smooth line between the corners.
                let full = mask.clamp(0., 1.);
                let full = full * (2. - full);
                // Neither side of that may be larger than a thin branch allows.
                let height = if mask > 0. {
                    thick.min(on.radius * 2.) * full * lump
                } else {
                    (thick * mask * 0.5).max(on.radius * -0.5)
                };
                masks.push(mask);
                Vertex {
                    position: (on.position + on.out * height).to_array(),
                    normal: (on.out * (1. - full) * 0.7).to_array(),
                    // Finer than the bark below.
                    uv: [c as f32 / columns as f32 * on.tiling * 2., on.uv[1] * 2.],
                    color,
                    turn: [0.; 2],
                    wind: [0., on.swing, 0., part.phase],
                }
            });
            rows.push(row.collect());
        }
        sheet(out, &rows, true, |r, c| {
            let at = |r: usize, c: usize| masks[r * (columns + 1) + c];
            at(r, c)
                .max(at(r + 1, c))
                .max(at(r, c + 1))
                .max(at(r + 1, c + 1))
                > 0.
        });
    }
}

#[cfg(test)]
mod tests {
    use crate::{Quality, mesh};
    use tree_grow::{Limits, Vec3, grow};
    use tree_model::{Kind, Model};

    /// On a thin twig the hidden part of a thick shell must not come out on the other side.
    #[test]
    fn snow_stays_above_a_twig() {
        let mut model = Model::new("");
        let twig = model.add(Kind::Branch, "", model.root()).unwrap();
        let g = model.generator_mut(twig).unwrap();
        for (key, value) in [
            ("radius", 0.01),
            ("length", 2.),
            ("angle", 90.),
            ("gnarl", 0.),
        ] {
            g.set_number(key, value);
        }
        g.set_number("first", 0.);
        let snow = model.add(Kind::Shell, "", twig).unwrap();
        let g = model.generator_mut(snow).unwrap();
        g.set_choice("side", "above");
        g.set_number("thickness", 0.3);
        let plant = grow(&model, Limits::default());
        let spine = plant.spine(&plant.parts[0]);
        for quality in [Quality::Low, Quality::High] {
            let out = mesh(&model, &plant, quality);
            let section = out.sections.iter().find(|s| s.generator == 2).unwrap();
            assert!(!section.range().is_empty());
            for &i in &out.indices[section.range()] {
                let at = Vec3::from(out.vertices[i as usize].position);
                let near = spine.iter().map(|p| p.position.distance(at));
                let near = near.fold(f32::INFINITY, f32::min);
                assert!(near < 0.12, "{quality:?}: {near} m away");
                let below = spine
                    .iter()
                    .map(|p| p.position.y)
                    .fold(f32::INFINITY, f32::min);
                assert!(at.y > below - 0.0101, "{quality:?}: hangs below the twig");
            }
        }
    }
}
