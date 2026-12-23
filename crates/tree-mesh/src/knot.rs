//! Knots: burls, the scars of lost branches, and hollows.
use crate::hollow::{Cave, cut, wall};
use crate::noise::noise;
use crate::skin::{Skin, Spot, sheet};
use crate::{Mesh, Quality, Vertex};
use std::f32::consts::TAU;
use tree_grow::chance::{child, salt};
use tree_grow::{Mark, Part, Vec3};
use tree_model::Generator;

/// How far from the middle the collar of bark ends and the wood begins.
const INNER: f32 = 0.52;

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Burl,
    Scar,
    Hollow,
}
/// What knots of a generator are made of.
pub struct KnotMaker {
    form: Form,
    rise: f32,
    /// How deep a hollow is compared to its width.
    depth: f32,
    lumps: f32,
    pitch: f32,
    sides: usize,
    rings: usize,
}
impl KnotMaker {
    pub fn new(g: &Generator, quality: Quality) -> Self {
        Self {
            form: match g.choice("form") {
                "scar" => Form::Scar,
                "hollow" => Form::Hollow,
                _ => Form::Burl,
            },
            rise: g.number("rise"),
            depth: g.number("depth"),
            lumps: g.number("lumps"),
            pitch: 1. / g.number("lump_size"),
            sides: ((14. * quality.sides()) as usize).max(5),
            rings: ((g.number("rings") * quality.sides()).round() as usize).max(2),
        }
    }

    /// Whether it opens the bark.
    pub fn opens(&self) -> bool {
        self.form == Form::Hollow && self.depth > 0.
    }
    /// The bark at a place across and along a knot, compared to half its size.
    fn on(part: &Part, mark: &Mark, skin: &Skin, [x, y]: [f32; 2]) -> Spot {
        let (roll_sin, roll_cos) = libm::sincosf(mark.roll);
        let (x, y) = (x * mark.size.x * 0.5, y * mark.size.y * 0.5);
        let (x, y) = (x * roll_cos - y * roll_sin, x * roll_sin + y * roll_cos);
        let middle = skin.at(part.place, mark.around);
        let turn = (x / middle.radius.max(1e-5)).clamp(-1.4, 1.4);
        skin.at(part.place + y / skin.length, mark.around + turn)
    }
    /// Opens the bark under a hollow, in the triangles from `start` on.
    pub fn open(&self, out: &mut Mesh, start: usize, (part, mark): (&Part, &Mark), skin: &Skin) {
        // Under the middle of the collar, which hides the edge.
        let share = f32::midpoint(INNER, 1.);
        let outline: Vec<Vec3> = (0..12)
            .map(|i| {
                let (sin, cos) = libm::sincosf(i as f32 / 12. * TAU);
                Self::on(part, mark, skin, [cos * share, sin * share]).position
            })
            .collect();
        cut(out, start, &outline, skin.at(part.place, mark.around).out);
    }

    /// Adds a knot. `bark` is the colour of the branch, `wood` that of the middle. Without a mesh
    /// for the inside, the wood wears the picture of the bark.
    pub fn add(
        &self,
        (out, inside): (&mut Mesh, Option<&mut Mesh>),
        (part, mark): (&Part, &Mark),
        skin: &Skin,
        (bark, wood): ([u8; 4], [u8; 4]),
    ) {
        let key = child(part.key, salt("lumps"));
        let middle = skin.at(part.place, mark.around);
        // A corner at a share `f` of the way to the edge, `h` widths above the bark.
        let corner = |side: usize, f: f32, h: f32, color: [u8; 4]| {
            let angle = (side % self.sides) as f32 / self.sides as f32 * TAU;
            let (sin, cos) = libm::sincosf(angle);
            let at = Vec3::new(cos * f, sin * f, 0.) * self.pitch * 1.5 + Vec3::splat(64.);
            // The outline is uneven too, and all rings follow it.
            let ragged = noise(
                key ^ 1,
                Vec3::new(cos, sin, 0.) * self.pitch + Vec3::splat(64.),
            );
            let f = f * (1. + 0.3 * self.lumps * ragged);
            let on = Self::on(part, mark, skin, [cos * f, sin * f]);
            // The edge is a little under the bark, so that there is no gap.
            let edge = 0.012 * (h <= 0.) as u8 as f32;
            let height = h * (1. + self.lumps * noise(key, at)) - edge;
            // Light runs over the edge as if there were none.
            let lean = ((f - 0.7) / 0.3).clamp(0., 1.);
            Vertex {
                position: (on.position + on.out * (height * mark.size.x)).to_array(),
                normal: (on.out * lean).to_array(),
                uv: on.uv,
                color,
                turn: [0.; 2],
                wind: [0., on.swing, 0., part.phase],
            }
        };
        let ring = |f: f32, h: f32, color| -> Vec<Vertex> {
            (0..=self.sides)
                .map(|side| corner(side, f, h, color))
                .collect()
        };
        let smooth = |t: f32| t * t * (3. - 2. * t);
        let steps = |n: usize| (0..=n).map(move |i| i as f32 / n as f32);
        if self.form == Form::Burl {
            let rows: Vec<_> = steps(self.rings)
                .map(|t| ring(1. - t, self.rise * smooth(1. - (1. - t) * (1. - t)), bark))
                .collect();
            sheet(out, &rows, true, |_, _| true);
            return;
        }
        // The collar grows around the wound, and is highest just before its edge.
        let collar = self.rings.div_ceil(2) + 1;
        let rows: Vec<_> = steps(collar)
            .map(|t| {
                let h = smooth((t / 0.75).min(1.)) - 0.25 * smooth((t * 4. - 3.).max(0.));
                ring(1. - (1. - INNER) * t, self.rise * h, bark)
            })
            .collect();
        sheet(out, &rows, true, |_, _| true);
        if self.opens() {
            let deep = (self.depth * mark.size.x).min(1.2 * middle.radius);
            let cave = Cave {
                key: key ^ 3,
                inward: -middle.out * deep,
                rings: self.rings + 1,
                uneven: 0.4 * self.lumps,
            };
            let mut opening = ring(INNER, self.rise * 0.75, wood);
            opening.pop();
            // Light gets in only so far. The wood goes on over the edge, and its picture with it.
            let up = skin.at(part.place + deep / skin.length, mark.around).uv;
            let climb = [0, 1].map(|i| up[i] - middle.uv[i]);
            let change = |mut v: Vertex, t: f32| {
                let light = libm::expf(-3.2 * t);
                for c in &mut v.color[..3] {
                    *c = (f32::from(*c) * light) as u8;
                }
                (0..2).for_each(|i| v.uv[i] += climb[i] * t);
                v
            };
            let (mut rings, end) = cave.rings(&opening, change);
            rings.insert(0, opening);
            wall(inside.unwrap_or(out), &rings, end);
            return;
        }
        let (floor, dome, dark) = match self.form {
            Form::Hollow => (0.02, 0., 0.1),
            _ => (0.45, 0.2, 1.),
        };
        // Dark where the collar lies over it, and uneven like old wood.
        let shade = |row: Vec<Vertex>, i: usize, much: f32| -> Vec<Vertex> {
            let tone = |side: usize| {
                let at = Vec3::new((side % self.sides) as f32 * 0.7, i as f32 * 0.9, 3.);
                much * (0.85 + 0.35 * noise(key ^ 2, at + Vec3::splat(64.)))
            };
            let row = row.into_iter().enumerate().map(|(side, mut v)| {
                for c in &mut v.color[..3] {
                    *c = (f32::from(*c) * tone(side)).clamp(0., 255.) as u8;
                }
                v
            });
            row.collect()
        };
        let mut rows = vec![shade(ring(INNER, self.rise * 0.75, wood), 0, 0.45)];
        for (i, t) in steps((self.rings / 2).max(1)).enumerate() {
            let deep = 1. + (dark - 1.) * (0.6 + 0.4 * t);
            let h = self.rise * (floor + dome * smooth(t));
            rows.push(shade(ring(INNER * 0.88 * (1. - t), h, wood), i + 1, deep));
        }
        sheet(inside.unwrap_or(out), &rows, true, |_, _| true);
    }
}
