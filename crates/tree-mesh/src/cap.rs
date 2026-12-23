//! Ends of branches: a rim of bark around bare wood.
use crate::noise::noise;
use crate::skin::{Skin, sheet};
use crate::{Mesh, Quality, Vertex};
use std::f32::consts::TAU;
use tree_grow::chance::{child, salt, share};
use tree_grow::{Part, Vec3};
use tree_model::Generator;

/// What caps of a generator are made of. Lengths are shares of the radius.
pub struct CapMaker {
    rim: f32,
    rim_height: f32,
    depth: f32,
    slant: f32,
    splinters: f32,
    pitch: f32,
    rings: usize,
}
impl CapMaker {
    pub fn new(g: &Generator, quality: Quality) -> Self {
        Self {
            rim: g.number("rim"),
            rim_height: g.number("rim_height"),
            depth: g.number("depth"),
            slant: libm::tanf(g.number("slant").to_radians()),
            splinters: g.number("splinters"),
            pitch: 1. / g.number("splinter_size"),
            rings: ((g.number("rings") * quality.sides()).round() as usize).max(1),
        }
    }

    /// Closes the end of a branch. `bark` is the colour of the branch, `wood` that inside.
    pub fn add(
        &self,
        (out, inside): (&mut Mesh, &mut Mesh),
        part: &Part,
        skin: &Skin,
        (bark, wood): ([u8; 4], [u8; 4]),
    ) {
        let tip = skin.tip();
        let up = tip.rotation * Vec3::Z;
        let key = child(part.key, salt("splinters"));
        let lean = share(part.key, salt("slant")) * TAU;
        let radius = tip.radius;
        // A corner at a share of the way from the middle to the bark, and how high it is.
        let corner = |side: usize, f: f32, h: f32, rough: f32, color: [u8; 4]| {
            let angle = (side % skin.sides) as f32 / skin.sides as f32 * TAU;
            let (sin, cos) = libm::sincosf(angle);
            let edge = skin.corner(&tip, side) - tip.position;
            let slope = self.slant * (1. + f * libm::cosf(angle - lean));
            let at = Vec3::new(cos * f, sin * f, 0.) * self.pitch + Vec3::splat(64.);
            // Splinters stand up more than they go down.
            let spike = noise(key, at) + 0.5 * noise(key, at * 2.3);
            let height = h + (slope + self.splinters * rough * (spike + 0.35)) * rough.min(1.);
            Vertex {
                position: (tip.position + edge * f + up * (height * radius)).to_array(),
                normal: [0.; 3],
                uv: [0.5 + 0.5 * f * cos, 0.5 + 0.5 * f * sin],
                color,
                turn: [0.; 2],
                wind: [0., tip.swing, 0., part.phase],
            }
        };
        // Bark goes on over the rim as it came up the branch.
        let edge_of = |side: usize| {
            skin.at(1., side as f32 / skin.sides as f32 * TAU * 0.9999)
                .uv
        };
        let ring = |f: f32, h: f32, rough: f32, color| -> Vec<Vertex> {
            (0..=skin.sides)
                .map(|side| corner(side, f, h, rough, color))
                .collect()
        };
        let inner = 1. - self.rim;
        // The bark goes up from the last ring of the branch, and over the rim.
        let edge = [
            ring(1., 0., 0., bark),
            ring(1. - 0.2 * self.rim, self.rim_height, 1., bark),
            ring(inner, self.rim_height * 0.9, 1., bark),
        ];
        let mut edge = edge;
        for (row, up) in edge.iter_mut().zip([0., 0.5, 1.]) {
            for (side, v) in row.iter_mut().enumerate() {
                let [x, y] = edge_of(side);
                v.uv = [x, y + up * (self.rim + self.rim_height) * skin.turns()];
            }
        }
        sheet(out, &edge, true, |_, _| true);
        // Then down to the wood, which is hollow or raised.
        let mut floor = vec![ring(inner, self.rim_height * 0.9, 1., wood)];
        for i in 0..=self.rings {
            let t = i as f32 / self.rings as f32;
            let f = inner * (0.97 - 0.97 * t);
            let h = self.depth * (1. - (1. - t) * (1. - t));
            floor.push(ring(f, h, 1., wood));
        }
        // Torn wood is darker where it is deep, and no two fibres are the same.
        for (i, row) in floor.iter_mut().enumerate() {
            for (side, v) in row.iter_mut().enumerate() {
                let side = (side % skin.sides) as f32;
                let at = Vec3::new(side * 0.83, i as f32 * 0.6, 7.) + Vec3::splat(64.);
                let tone = 1. + self.splinters.min(1.) * (0.6 * noise(key ^ 1, at) - 0.2);
                for c in &mut v.color[..3] {
                    *c = (f32::from(*c) * tone).clamp(0., 255.) as u8;
                }
            }
        }
        sheet(inside, &floor, true, |_, _| true);
    }
}
