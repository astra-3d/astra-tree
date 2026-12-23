//! Fins: shelf mushrooms and strips of peeling bark.
use crate::noise::noise;
use crate::skin::{Skin, Spot, sheet};
use crate::{Mesh, Quality, Vertex};
use std::f32::consts::PI;
use tree_grow::chance::{child, salt};
use tree_grow::{Mark, Part, Vec3};
use tree_model::Generator;

/// What fins of a generator are made of. Lengths are shares of the width.
pub struct FinMaker {
    strip: bool,
    lift: f32,
    curl: f32,
    thickness: f32,
    level: f32,
    lumps: f32,
    pitch: f32,
    rows: usize,
    columns: usize,
}
impl FinMaker {
    pub fn new(g: &Generator, quality: Quality) -> Self {
        let strip = g.choice("form") == "strip";
        let rows = (g.number("rings") * quality.sides()).round() as usize;
        Self {
            strip,
            lift: g.number("peel").to_radians(),
            curl: g.number("curl_in").to_radians(),
            thickness: g.number("thickness"),
            level: g.number("level"),
            lumps: g.number("lumps"),
            pitch: 1. / g.number("lump_size"),
            rows: rows.max(2),
            columns: if strip {
                (4. * quality.sides()).round() as usize
            } else {
                (10. * quality.sides()).round() as usize
            }
            .max(2),
        }
    }

    /// Adds a fin with the colours of its upper or outer and of its other side.
    pub fn add(
        &self,
        out: &mut Mesh,
        (part, mark): (&Part, &Mark),
        skin: &Skin,
        colors: [[u8; 4]; 2],
    ) {
        let on = skin.at(part.place, mark.around);
        for (under, color) in colors.into_iter().enumerate() {
            let rows = (0..=self.rows).map(|r| {
                let row = (0..=self.columns).map(|c| {
                    // The other side runs the other way, so it faces the other way.
                    let c = if under == 1 { self.columns - c } else { c };
                    let r = r as f32 / self.rows as f32;
                    let c = c as f32 / self.columns as f32;
                    if self.strip {
                        self.strip(part, mark, &on, (r, c), under == 1, color)
                    } else {
                        self.shelf(part, mark, &on, (r, c), under == 1, color)
                    }
                });
                row.collect()
            });
            sheet(out, &rows.collect::<Vec<_>>(), false, |_, _| true);
        }
    }

    /// A half disc that stands out from the bark, from its rim to its root.
    fn shelf(
        &self,
        part: &Part,
        mark: &Mark,
        on: &Spot,
        (r, c): (f32, f32),
        under: bool,
        color: [u8; 4],
    ) -> Vertex {
        // Shelves grow level, unless the bark itself is.
        let up = on.along * if on.along.y < 0. { -1. } else { 1. };
        let level = up.lerp(Vec3::Y, self.level).normalize_or(up);
        let away = on.out - level * on.out.dot(level);
        let (up, away) = if away.length() > 0.3 {
            (level, away.normalize_or(on.out))
        } else {
            (up, on.out)
        };
        let side = up.cross(away);
        let width = mark.size.x;
        let v = 1. - r;
        // The bark curves away from a wide shelf, so its root is further inside.
        let half = width * 0.5;
        let root = (half * half / (2. * on.radius.max(half * 0.5))) + 0.05 * width;
        let (sin, cos) = libm::sincosf(PI * (1. - c));
        let key = child(part.key, salt("lumps"));
        let at = Vec3::new(cos, sin, 0.) * self.pitch + Vec3::splat(64.);
        let wave = noise(key, at);
        let reach = v * (1. + 0.4 * self.lumps * wave);
        let body = self.thickness * width * (1. - v * v);
        let height = if under { -0.3 * body } else { body }
            - libm::sinf(self.curl) * mark.size.y * v * v
            + self.lumps * 0.15 * width * wave * v * v;
        // Rings of growth from a dark root to a pale rim, a little uneven around it.
        let year = noise(key, Vec3::new(v * 9. + 0.5 * wave, 0., 9.));
        let pale = ((v - 0.86) / 0.14).clamp(0., 1.);
        let ring = 0.42 + 0.4 * v + 0.45 * year + 0.75 * pale;
        let ring = ring.max(0.25);
        let [red, green, blue, a] = color;
        let shade = |x: u8| (f32::from(x) * if under { 1. } else { ring }).min(255.) as u8;
        Vertex {
            position: (on.position - away * root
                + side * (cos * reach * half)
                + away * (sin * reach * (mark.size.y + root))
                + up * height)
                .to_array(),
            normal: [0.; 3],
            uv: [0.5 + 0.5 * cos * v, sin * v],
            color: [shade(red), shade(green), shade(blue), a],
            turn: [0.; 2],
            wind: [0., on.swing, 0., part.phase],
        }
    }

    /// A piece of bark that comes off, from where it still holds to its free end.
    fn strip(
        &self,
        part: &Part,
        mark: &Mark,
        on: &Spot,
        (s, c): (f32, f32),
        under: bool,
        color: [u8; 4],
    ) -> Vertex {
        let (sin, cos) = libm::sincosf(mark.roll);
        let across = on.along.cross(on.out);
        let along = on.along * cos + across * sin;
        let side = along.cross(on.out);
        let (width, length) = (mark.size.x, mark.size.y);
        // The way along the strip, which bends away from the bark more and more.
        const STEPS: usize = 12;
        let mut place = on.position - on.out * (0.02 * width);
        let mut bend = 0.;
        for i in 0..STEPS {
            let t = (i as f32 + 0.5) / STEPS as f32 * s;
            bend = self.lift * t.sqrt() + self.curl * t * t;
            let (sin, cos) = libm::sincosf(bend);
            place += (along * cos + on.out * sin) * (length * s / STEPS as f32);
        }
        let (sin, cos) = libm::sincosf(bend);
        let normal = on.out * cos - along * sin;
        let x = c * 2. - 1.;
        let key = child(part.key, salt("lumps"));
        let edge = noise(
            key,
            Vec3::new(x.signum() * 7., s * self.pitch * 2., 0.) + Vec3::splat(64.),
        );
        let half = width * 0.5 * (1. - 0.3 * s) * (1. + self.lumps * edge * s.min(1.));
        // It keeps the round shape of the branch it was on.
        let turn = (x * half / on.radius.max(1e-5)).clamp(-1.4, 1.4);
        let (turn_sin, turn_cos) = libm::sincosf(turn);
        let body = 0.5 * self.thickness * width * (1. - x * x) * (1. - s * s);
        Vertex {
            position: (place
                + side * (on.radius * turn_sin)
                + normal * (on.radius * (turn_cos - 1.) + if under { -body } else { body }))
            .to_array(),
            normal: [0.; 3],
            uv: [c, s * length / width.max(1e-5)],
            color,
            turn: [0.; 2],
            wind: [0., on.swing, 0.05 * length * s, part.phase],
        }
    }
}
