//! Trunks from one piece: roots and knots are shaped out of the body, and one picture is mixed
//! for each from bark, cracks, dirt, moss and whatever else lies on it.
use crate::noise::noise;
use crate::shell::ShellMaker;
use crate::skin::sheet;
use crate::{Mesh, Quality, Vertex};
use std::f32::consts::{PI, TAU};
use tree_grow::chance::{child, salt, share, signed, wander};
use tree_grow::{Branch, Mark, Point, Vec3};
use tree_model::Generator;
use tree_texture::{Photo, Texture};

/// How far below the ground it goes, in metres for a trunk that is one metre thick.
const UNDER: f32 = 0.22;
/// Places along each side of the net that holds what changes slowly over the bark.
const NET: usize = 257;

fn step(low: f32, high: f32, v: f32) -> f32 {
    let t = ((v - low) / (high - low)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// The larger one, with a soft edge between.
fn soft_max(a: f32, b: f32, soft: f32) -> f32 {
    let h = (0.5 + 0.5 * (a - b) / soft).clamp(0., 1.);
    b + (a - b) * h + soft * h * (1. - h)
}
/// The short way around from one angle to another.
fn apart(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// A root that leaves the body.
struct Root {
    key: u64,
    angle: f32,
    /// How far from the middle it goes under, and how high it starts on the body.
    reach: f32,
    height: f32,
    wide: f32,
    /// Where one that forks leaves the other.
    from: f32,
    side: f32,
}
/// A knot in the body.
#[derive(Clone, Copy)]
struct Knot {
    key: u64,
    around: f32,
    height: f32,
    half: [f32; 2],
    roll: f32,
    rise: f32,
    /// How deep and dark its middle is, from 0 to 1.
    hole: f32,
}
impl Knot {
    /// Where a place is, compared to the knot's own half width and height.
    fn local(&self, across: f32, along: f32) -> [f32; 2] {
        let (sin, cos) = libm::sincosf(self.roll);
        [
            (across * cos + along * sin) / self.half[0],
            (along * cos - across * sin) / self.half[1],
        ]
    }
    /// How far it stands out at this distance from its middle.
    fn swell(&self, d: f32) -> f32 {
        if d > 1.6 {
            return 0.;
        }
        // A broad foot, a thick lip, and a dent within it.
        let foot = 0.5 * step(1.6, 0.6, d);
        let lip = 0.75 * libm::expf(-libm::powf((d - 0.52) / 0.24, 2.));
        let dent = (0.3 + 0.9 * self.hole) * step(0.5, 0.1, d);
        self.rise * self.half[0] * 2. * (foot + lip - dent)
    }
}

/// The form of a body.
pub struct Form {
    spine: Vec<Point>,
    length: f32,
    radius: f32,
    ridge: f32,
    foot: f32,
    uneven: f32,
    key: u64,
    roots: Vec<Root>,
    knots: Vec<Knot>,
}
impl Form {
    /// Whether branches of this generator are made this way when they grow from the ground.
    pub fn wanted(g: &Generator) -> bool {
        g.choice("body") == "sculpted"
    }

    pub fn new(g: &Generator, key: u64, branch: &Branch, spine: &[Point]) -> Self {
        let count = branch.ridges.max(1);
        let (reach, high) = (g.number("reach"), g.number("root_height"));
        let mut roots = Vec::new();
        for i in 0..count {
            let key = child(child(key, salt("root")), u64::from(i));
            let even = (i as f32 + 0.32 * signed(key, salt("angle"))) / count as f32;
            let long = 0.6 + 0.4 * share(key, salt("long"));
            let root = Root {
                key,
                angle: even * TAU,
                reach: branch.radius + reach * long,
                height: (high * (0.5 + 0.5 * share(key, salt("high")))).max(0.02),
                wide: branch.radius * (0.2 + 0.12 * share(key, salt("wide"))),
                from: 0.,
                side: 0.,
            };
            // Some fork on their way.
            if share(key, salt("fork")) < 0.6 {
                let key = child(key, 1);
                roots.push(Root {
                    key,
                    reach: branch.radius + reach * long * 0.78,
                    height: root.height * 0.55,
                    wide: root.wide * 0.75,
                    from: branch.radius * 1.15,
                    side: if share(key, 0) < 0.5 { 0.42 } else { -0.42 },
                    ..root
                });
            }
            roots.push(root);
        }
        if reach <= 0. || high <= 0. {
            roots.clear();
        }
        Self {
            spine: spine.to_vec(),
            length: branch.length,
            radius: branch.radius,
            ridge: g.number("ridges"),
            foot: g.number("flare_height"),
            uneven: g.number("uneven"),
            key,
            roots,
            knots: Vec::new(),
        }
    }

    pub fn add_knot(&mut self, g: &Generator, key: u64, place: f32, mark: &Mark) {
        self.knots.push(Knot {
            key,
            around: mark.around,
            height: place * self.length,
            half: [(mark.size.x * 0.5).max(1e-3), (mark.size.y * 0.5).max(1e-3)],
            roll: mark.roll,
            rise: g.number("rise"),
            hole: match g.choice("form") {
                "hollow" => 1.,
                "scar" => 0.45,
                _ => 0.2,
            },
        });
    }

    fn point(&self, height: f32) -> Point {
        let last = self.spine.len() - 1;
        let x = (height / self.length).clamp(0., 1.) * last as f32;
        let i = (x as usize).min(last - 1);
        let (a, b, t) = (self.spine[i], self.spine[i + 1], x - i as f32);
        let mut p = Point {
            position: a.position.lerp(b.position, t),
            rotation: a.rotation.lerp(b.rotation, t),
            radius: a.radius + (b.radius - a.radius) * t,
            ridge: 0.,
            swing: a.swing + (b.swing - a.swing) * t,
        };
        if height < 0. {
            p.position += p.rotation * Vec3::Z * height;
        }
        p
    }

    /// The distance of the bark from the middle.
    fn radius(&self, angle: f32, height: f32, middle: f32) -> f32 {
        let (sin, cos) = libm::sincosf(angle);
        let up = height / self.radius;
        let fade = step(self.length, self.length * 0.6, height);
        let broad = noise(
            self.key,
            Vec3::new(cos * 1.3, sin * 1.3, up * 0.8) + Vec3::splat(99.),
        );
        let small = noise(
            self.key ^ 7,
            Vec3::new(cos * 3.1, sin * 3.1, up * 1.4) + Vec3::splat(99.),
        );
        let mut r = middle * (1. + self.uneven * fade * (0.16 * broad + 0.09 * small));
        // Muscles of the trunk run up from its roots.
        if self.ridge > 0. {
            let mut near = 0_f32;
            for root in self.roots.iter().filter(|r| r.from == 0.) {
                let bow = 0.35 * wander(root.key, salt("bow"), up * 0.7 + 3.);
                let off = apart(angle - root.angle - bow) / 0.36;
                near = near.max(libm::expf(-off * off));
            }
            let deep = self.ridge * libm::expf(-height.max(0.) / self.foot);
            r *= 1. - 0.45 * deep * (1. - near);
        }
        let soft = self.radius * 0.1;
        for root in &self.roots {
            if height > root.height * 1.4 {
                continue;
            }
            // It comes down steeply and runs out level.
            let t = height / root.height;
            let slope = if t > 0. {
                libm::powf(t.min(1.), 0.5)
            } else {
                t * 1.6
            };
            let far = root.reach + (middle * 0.96 - root.reach) * slope;
            if far <= r * 0.8 {
                continue;
            }
            let along = (far - self.radius) / self.radius;
            let bend = 0.3 * wander(root.key, salt("bend"), along * 1.3 + 2.) * along.clamp(0., 1.);
            let fork = root.side * step(root.from, root.from + self.radius * 1.4, far);
            // Round on top, broad where it touches the ground.
            let wide = root.wide * (1. + 0.7 * (1. - t.clamp(0., 1.))) / far.max(1e-3);
            let off = apart(angle - root.angle - bend - fork) / wide;
            if off.abs() > 3. {
                continue;
            }
            // Blunt at its end.
            let own = middle * 0.8
                + (far - middle * 0.8) * libm::expf(-off * off * off * off * 0.7 - off * off * 0.4);
            r = soft_max(r, own, soft);
        }
        for knot in &self.knots {
            let along = height - knot.height;
            if along.abs() > knot.half[0].max(knot.half[1]) * 1.7 {
                continue;
            }
            let [x, y] = knot.local(apart(angle - knot.around) * r, along);
            let ragged = noise(knot.key, Vec3::new(x, y, 0.) * 1.6 + Vec3::splat(64.));
            r += knot.swell((x * x + y * y).sqrt() * (1. + 0.18 * ragged));
        }
        r.max(middle * 0.3)
    }

    /// A place on the bark, the way out from the middle, and what moves there.
    pub fn at(&self, angle: f32, height: f32) -> (Vec3, Vec3, Point) {
        let p = self.point(height);
        let (sin, cos) = libm::sincosf(angle);
        let out = p.rotation * Vec3::new(cos, sin, 0.);
        (
            p.position + out * self.radius(angle, height, p.radius),
            out,
            p,
        )
    }

    /// Heights from the lowest to the tip with even steps on the bark, along roots as well.
    fn heights(&self, count: usize) -> Vec<f32> {
        const FINE: usize = 600;
        let low = -UNDER * self.radius;
        let at = |i: usize| {
            let t = i as f32 / FINE as f32;
            low + (self.length - low) * t * t
        };
        let ways: Vec<f32> = if self.roots.is_empty() {
            vec![0., 2., 4.]
        } else {
            self.roots.iter().map(|r| r.angle).collect()
        };
        let mut before: Vec<Vec3> = ways.iter().map(|w| self.at(*w, low).0).collect();
        let mut sums = vec![0.];
        for i in 1..=FINE {
            let mut far = 0.;
            for (way, before) in ways.iter().zip(&mut before) {
                let now = self.at(*way, at(i)).0;
                far += now.distance(*before);
                *before = now;
            }
            sums.push(sums[i - 1] + far / ways.len() as f32);
        }
        let mut next = 0;
        (0..count)
            .map(|k| {
                let want = sums[FINE] * k as f32 / (count - 1) as f32;
                while next + 1 < FINE && sums[next + 1] < want {
                    next += 1;
                }
                let t = (want - sums[next]) / (sums[next + 1] - sums[next]).max(1e-9);
                at(next) + (at(next + 1) - at(next)) * t.clamp(0., 1.)
            })
            .collect()
    }

    /// Angles around it, closer together where roots stand out.
    fn turns(&self, count: usize) -> Vec<f32> {
        const FINE: usize = 720;
        let at = |i: usize| self.at(i as f32 / FINE as f32 * TAU, 0.03 * self.radius).0;
        let mut sums = vec![0.];
        let mut before = at(0);
        for i in 1..=FINE {
            let now = at(i % FINE);
            // Those higher up need some between the roots too.
            let far = now.distance(before) + 0.5 * TAU * self.radius / FINE as f32;
            sums.push(sums[i - 1] + far);
            before = now;
        }
        let mut next = 0;
        (0..count)
            .map(|k| {
                let want = sums[FINE] * k as f32 / count as f32;
                while next + 1 < FINE && sums[next + 1] < want {
                    next += 1;
                }
                let t = (want - sums[next]) / (sums[next + 1] - sums[next]);
                (next as f32 + t) / FINE as f32
            })
            .collect()
    }

    /// The triangles, with the picture's mean colour.
    pub fn mesh(&self, quality: Quality, phase: f32, color: [u8; 3]) -> Mesh {
        let (columns, rows) = match quality {
            Quality::Cinematic => (288, 320),
            Quality::High => (84, 46),
            Quality::Medium => (48, 26),
            Quality::Low | Quality::Billboard => (24, 14),
        };
        let heights = self.heights(rows + 1);
        let turns = self.turns(columns);
        let color = [color[0], color[1], color[2], 255];
        let rows: Vec<Vec<Vertex>> = (heights.iter().enumerate())
            .map(|(r, &height)| {
                let row = (0..=columns).map(|c| {
                    let share = turns[c % columns];
                    let turn = share * TAU;
                    let (position, _, p) = self.at(turn, height);
                    Vertex {
                        position: position.to_array(),
                        normal: [0.; 3],
                        uv: [
                            if c == columns { 1. } else { share },
                            r as f32 / rows as f32,
                        ],
                        color,
                        turn: [0.; 2],
                        wind: [0., p.swing, 0., phase],
                    }
                });
                row.collect()
            })
            .collect();
        let mut out = Mesh::default();
        sheet(&mut out, &rows, true, |_, _| true);
        // The tip.
        let first = out.vertices.len() as u32;
        let top = &rows[rows.len() - 1][..columns];
        let up = (self.point(self.length).rotation * Vec3::Z).to_array();
        out.vertices
            .extend(top.iter().map(|v| Vertex { normal: up, ..*v }));
        for i in 1..columns as u32 - 1 {
            out.indices.extend([first, first + i, first + i + 1]);
        }
        out
    }
}

/// Something that lies on the bark in a layer.
pub struct Layer {
    pub shell: ShellMaker,
    pub key: u64,
    /// Where it starts and ends, from 0 to 1.
    pub range: [f32; 2],
    pub color: [u8; 4],
    pub photo: Option<Photo>,
}

/// A picture that repeats, small enough for the one it is drawn into.
struct Tile {
    side: usize,
    /// Its colour compared to its mean, in light, and the brightness of that.
    color: Vec<[f32; 4]>,
    normal: Vec<[f32; 2]>,
}
impl Tile {
    fn new(photo: Option<&Photo>, halvings: usize) -> Self {
        let Some(photo) = photo else {
            return Self {
                side: 1,
                color: vec![[1.; 4]],
                normal: vec![[0.; 2]],
            };
        };
        let light = lights();
        let mut side = photo.side();
        let mut color: Vec<[f32; 4]> = (photo.color_pixels().iter())
            .map(|p| {
                let [r, g, b] = [0, 1, 2].map(|i| light[usize::from(p[i])] / photo.level);
                [r, g, b, r * 0.3 + g * 0.6 + b * 0.1]
            })
            .collect();
        let mut normal: Vec<[f32; 2]> = (photo.normal_pixels().iter())
            .map(|p| [0, 1].map(|i| f32::from(p[i]) / 127.5 - 1.))
            .collect();
        for _ in 0..halvings {
            color = half(&color, side);
            normal = half(&normal, side);
            side /= 2;
        }
        Self {
            side,
            color,
            normal,
        }
    }
    /// The colour and the slopes at a place, counted in repeats.
    fn at(&self, u: f32, v: f32) -> ([f32; 4], [f32; 2]) {
        let place = |x: f32| {
            let x = (x - x.floor()) * self.side as f32;
            let i = x as usize;
            (i % self.side, (i + 1) % self.side, x - i as f32)
        };
        let ((x, x1, s), (y, y1, t)) = (place(u), place(1. - (v - v.floor())));
        let four = [
            (y * self.side + x, (1. - s) * (1. - t)),
            (y * self.side + x1, s * (1. - t)),
            (y1 * self.side + x, (1. - s) * t),
            (y1 * self.side + x1, s * t),
        ];
        let (mut color, mut normal) = ([0.; 4], [0.; 2]);
        for (i, part) in four {
            (0..4).for_each(|c| color[c] += self.color[i][c] * part);
            (0..2).for_each(|c| normal[c] += self.normal[i][c] * part);
        }
        (color, normal)
    }
}
fn half<const N: usize>(from: &[[f32; N]], side: usize) -> Vec<[f32; N]> {
    let small = side / 2;
    (0..small * small)
        .map(|i| {
            let (x, y) = (i % small * 2, i / small * 2);
            std::array::from_fn(|c| {
                (from[y * side + x][c]
                    + from[y * side + x + 1][c]
                    + from[(y + 1) * side + x][c]
                    + from[(y + 1) * side + x + 1][c])
                    / 4.
            })
        })
        .collect()
}
fn lights() -> [f32; 256] {
    std::array::from_fn(|i| light(i as f32 / 255.))
}
fn light(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        libm::powf((v + 0.055) / 1.055, 2.4)
    }
}
fn stored(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * libm::powf(v, 1. / 2.4) - 0.055
    }
}

/// What changes slowly over the bark. All of it is a row of numbers, to mix it fast.
const SLOW: usize = 8;
/// Metres along the bark from the lowest row.
const ALONG: usize = 0;
/// Metres on the bark for one turn around the trunk at this place.
const TURN: usize = 1;
const HEIGHT: usize = 2;
/// How much lower than its surroundings it is, from -1 to 1.
const HOLLOW: usize = 3;
const WARP: usize = 4;
const TONE: usize = 5;
const PATCH: usize = 6;
const UP: usize = 7;

struct Net {
    values: Vec<[f32; SLOW]>,
    layers: Vec<Vec<f32>>,
}
impl Net {
    fn new(form: &Form, layers: &[Layer]) -> Self {
        let heights = form.heights(NET);
        let columns = NET - 1;
        let place = |c: usize| c as f32 / columns as f32 * TAU;
        let spots: Vec<(Vec3, Vec3)> = in_rows(NET, |r| {
            let row = (0..NET).map(|c| {
                let (at, out, _) = form.at(place(c % columns), heights[r]);
                (at, out)
            });
            row.collect()
        });
        let at = |r: usize, c: usize| spots[r * NET + c % columns].0;
        let mut values = vec![[0.; SLOW]; NET * NET];
        for c in 0..NET {
            for r in 1..NET {
                let far = at(r, c).distance(at(r - 1, c));
                values[r * NET + c][ALONG] = values[(r - 1) * NET + c][ALONG] + far;
            }
        }
        // Rows of one height keep together, or bark would shear between roots.
        for r in 0..NET {
            let mean = (0..columns)
                .map(|c| values[r * NET + c][ALONG])
                .sum::<f32>();
            let mean = mean / columns as f32;
            (0..NET).for_each(|c| {
                let own = &mut values[r * NET + c][ALONG];
                *own = *own * 0.35 + mean * 0.65;
            });
        }
        let mut scores = vec![vec![0.; NET * NET]; layers.len()];
        for r in 0..NET {
            for c in 0..NET {
                let (here, out) = spots[r * NET + c % columns];
                let (left, right) = (at(r, c + columns - 1), at(r, c + 1));
                let (below, above) = (at(r.saturating_sub(1), c), at((r + 1).min(NET - 1), c));
                let normal = (right - left).cross(above - below).normalize_or(out);
                // How far the bark some way to both sides stands out over this place.
                let wide = columns / 22;
                let sides = (at(r, c + columns - wide) + at(r, c + wide)) * 0.5;
                let hollow = (sides - here).dot(normal) / (0.12 * form.radius);
                let n = here / form.radius + Vec3::splat(77.);
                let key = form.key;
                let v = &mut values[r * NET + c];
                v[TURN] = right.distance(left) * 0.5 * columns as f32;
                v[HEIGHT] = heights[r];
                v[HOLLOW] = hollow.clamp(-1., 1.);
                v[WARP] = noise(key ^ 11, n * Vec3::new(1.6, 0.8, 1.6))
                    + 0.4 * noise(key ^ 12, n * Vec3::new(4., 2., 4.));
                v[TONE] = noise(key ^ 13, n * 1.1) + 0.5 * noise(key ^ 14, n * 3.);
                v[PATCH] = noise(key ^ 15, n * 2.2) + 0.6 * noise(key ^ 16, n * 5.5);
                v[UP] = normal.y;
                for (score, layer) in scores.iter_mut().zip(layers) {
                    let place = heights[r].max(0.) / form.length;
                    let [start, end] = layer.range;
                    let from = |bare: bool, gap: f32| if bare { gap } else { 1. };
                    let inside = from(start > 0., place - start).min(from(end < 1., end - place));
                    let inside = inside * form.length / layer.shell.patch / 2.;
                    score[r * NET + c] =
                        (layer.shell).mask(layer.key, here, normal, inside).max(-3.);
                }
            }
        }
        Self {
            values,
            layers: scores,
        }
    }
}

/// Fills rows side by side. The order is the same as one by one.
fn in_rows<T: Send>(rows: usize, row: impl Fn(usize) -> Vec<T> + Sync) -> Vec<T> {
    const AT_ONCE: usize = 8;
    let share = rows.div_ceil(AT_ONCE);
    let row = &row;
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..AT_ONCE)
            .map(|i| {
                let range = (i * share).min(rows)..((i + 1) * share).min(rows);
                scope.spawn(move || range.flat_map(row).collect::<Vec<T>>())
            })
            .collect();
        let mut out = Vec::new();
        for thread in threads {
            match thread.join() {
                Ok(part) => out.extend(part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        out
    })
}

/// A pixel before its relief: its colour in light, slopes, and how far it stands out.
type Mixed = ([f32; 3], [f32; 2], f32);

/// Mixes the picture of a body. `color` is what the bark has on average.
pub fn paint(
    form: &Form,
    g: &Generator,
    layers: &[Layer],
    color: [u8; 4],
    quality: Quality,
) -> Texture {
    let side: usize = match quality {
        Quality::Cinematic | Quality::High => 2048,
        Quality::Medium => 1024,
        Quality::Low | Quality::Billboard => 512,
    };
    let net = Net::new(form, layers);
    let dirt = g.number("dirt");
    let repeats = g.number("tiling").round().max(1.);
    // Metres that one picture of bark covers.
    let cover = TAU * form.radius / repeats;
    let total = net.values[(NET - 1) * NET][ALONG];
    let halvings = |photo: Option<&Photo>, metres: f32| {
        let pixels = photo.map_or(1., |p| p.side() as f32) / metres * total / side as f32;
        (0..4)
            .take_while(|i| pixels > 1.6 * (1 << i) as f32)
            .count()
    };
    let photo = g.texture();
    let bark = Tile::new(photo.as_ref(), halvings(photo.as_ref(), cover));
    const MOSS: f32 = 0.55;
    let tops: Vec<Tile> = (layers.iter())
        .map(|l| Tile::new(l.photo.as_ref(), halvings(l.photo.as_ref(), MOSS)))
        .collect();
    let base = [0, 1, 2].map(|i| light(f32::from(color[i]) / 255.));
    let mixed: Vec<Mixed> = in_rows(side, |y| {
        let v = 1. - (y as f32 + 0.5) / side as f32;
        let line = v * (NET - 1) as f32;
        let r = (line as usize).min(NET - 2);
        let t = line - r as f32;
        let row = (0..side).map(|x| {
            let u = (x as f32 + 0.5) / side as f32;
            let column = u * (NET - 1) as f32;
            let c = (column as usize).min(NET - 2);
            let s = column - c as f32;
            let corners = [
                (r * NET + c, (1. - s) * (1. - t)),
                (r * NET + c + 1, s * (1. - t)),
                ((r + 1) * NET + c, (1. - s) * t),
                ((r + 1) * NET + c + 1, s * t),
            ];
            let mut slow = [0.; SLOW];
            for (i, part) in corners {
                (0..SLOW).for_each(|k| slow[k] += net.values[i][k] * part);
            }
            let cover_of = |layer: usize| {
                let from = &net.layers[layer];
                corners.iter().map(|(i, part)| from[*i] * part).sum::<f32>()
            };
            pixel(
                form,
                (u, &slow),
                &bark,
                (base, cover, repeats, dirt),
                |crack, own| {
                    layers
                        .iter()
                        .enumerate()
                        .map(|(i, layer)| {
                            let once = (TAU * form.radius / MOSS).round().max(1.);
                            let twice =
                                libm::log2f((slow[TURN] / (TAU * form.radius)).max(1.)).round();
                            let across = u * once * libm::powf(2., twice);
                            let (moss, bump) = tops[i].at(across, slow[ALONG] / MOSS);
                            // It holds on in cracks and hollows first, and leaves the ridges bare.
                            let near = cover_of(i) * 0.5
                                + 0.95 * crack
                                + 0.6 * slow[HOLLOW]
                                + 0.35 * slow[PATCH]
                                + 0.55 * (moss[3] - 1.)
                                - 0.85
                                + own;
                            (step(0., 0.4, near), layer, moss, bump)
                        })
                        .collect()
                },
            )
        });
        row.collect()
    });

    // The mean, and how bright the brightest are.
    let mut sum = [0_f64; 3];
    for (c, _, _) in &mixed {
        (0..3).for_each(|i| sum[i] += f64::from(c[i]));
    }
    let mean = sum.map(|s| ((s / mixed.len() as f64) as f32).max(1e-4));
    const BRIGHT: f32 = 4.;
    let table: Vec<u8> = (0..=4096)
        .map(|i| (stored(i as f32 / 4096.) * 255.).round() as u8)
        .collect();
    let normal = in_rows(side, |y| {
        // Metres that a pixel is wide and high, nearly.
        let tall = total / side as f32;
        let row = (0..side).map(|x| {
            let at = |x: usize, y: usize| mixed[y * side + x].2;
            let wide = TAU * form.radius * 1.3 / side as f32;
            let dx = at((x + 1) % side, y) - at((x + side - 1) % side, y);
            let dy = at(x, y.saturating_sub(1)) - at(x, (y + 1).min(side - 1));
            let [a, b] = mixed[y * side + x].1;
            let n = Vec3::new(a - dx / (2. * wide), b - dy / (2. * tall), 1.);
            let n = n.normalize_or(Vec3::Z) * 127.5 + Vec3::splat(127.5);
            [n.x as u8, n.y as u8, n.z as u8, 255]
        });
        row.collect()
    });
    let color = (mixed.iter())
        .map(|(c, _, _)| {
            let [r, g, b] = [0, 1, 2]
                .map(|i| table[(c[i] / mean[i] / BRIGHT * 4096.).clamp(0., 4096.) as usize]);
            [r, g, b, 255]
        })
        .collect();
    let mean = mean.map(|m| (stored(m.min(1.)) * 255.).round() as u8);
    Texture::made("trunk", side, (color, normal), (mean, 1. / BRIGHT))
}

/// Mixes one place from all layers.
fn pixel<'a>(
    form: &Form,
    (u, slow): (f32, &[f32; SLOW]),
    bark: &Tile,
    (base, cover, repeats, dirt): ([f32; 3], f32, f32, f32),
    on_top: impl Fn(f32, f32) -> Vec<(f32, &'a Layer, [f32; 4], [f32; 2])>,
) -> Mixed {
    let (mut across, mut along) = (0.05 * slow[WARP], slow[ALONG] / cover);
    let mut out = 0.;
    // Bark flows around knots, and forms rings within them.
    let (mut ring, mut dark, mut near_knot) = (0., 0., 0_f32);
    for knot in &form.knots {
        let up = slow[HEIGHT] - knot.height;
        if up.abs() > knot.half[0].max(knot.half[1]) * 4. {
            continue;
        }
        let side = apart(u * TAU - knot.around) / TAU * slow[TURN];
        let [x, y] = knot.local(side, up);
        let ragged = noise(knot.key, Vec3::new(x, y, 0.) * 1.6 + Vec3::splat(64.));
        let d = (x * x + y * y).sqrt() * (1. + 0.18 * ragged);
        if d > 4. {
            continue;
        }
        const WITHIN: f32 = 0.7;
        let push = WITHIN * WITHIN / (d * d).max(WITHIN * WITHIN);
        across -= x * push * knot.half[0] / cover * step(4., 2., d);
        let inside = step(0.95, 0.55, d);
        let waves = libm::sinf(d * 26. + 2.5 * ragged + libm::atan2f(y, x) * 1.0);
        ring += inside * waves;
        dark = f32::max(dark, step(0.42, 0.12, d) * (0.45 + 0.5 * knot.hole));
        near_knot = near_knot.max(step(1.7, 0.8, d));
        out += inside * waves * 0.004 * (knot.half[0] / 0.1).min(2.);
        along += 0.1 * inside * y;
    }
    // Twice as many repeats where the bark is twice as wide, with a soft change.
    let level = libm::log2f((slow[TURN] / (cover * repeats)).max(1.)).min(3.);
    let (whole, part) = (level.floor(), step(0.3, 0.7, level - level.floor()));
    let times = libm::powf(2., whole) * repeats;
    let (mut tile, mut bump) = bark.at(u * times + across, along);
    if part > 0. {
        let (other, slope) = bark.at(u * times * 2. + across + 0.37, along + 0.21);
        (0..4).for_each(|i| tile[i] += (other[i] - tile[i]) * part);
        (0..2).for_each(|i| bump[i] += (slope[i] - bump[i]) * part);
    }
    let high = step(0.25, 1.35, tile[3]);
    let crack = 1. - high;
    // The photo, with deeper cracks and paler ridges.
    let deep = 0.42 + 0.78 * high;
    let tone = 1. + 0.2 * slow[TONE];
    let warm = 1. + 0.09 * slow[PATCH];
    let mut color = [0, 1, 2].map(|i| base[i] * tile[i] * deep * tone);
    color[0] *= warm;
    color[2] /= warm;
    let toward = |color: &mut [f32; 3], to: [f32; 3], much: f32| {
        (0..3).for_each(|i| color[i] += (to[i] - color[i]) * much.clamp(0., 1.));
    };
    // Grey lichen on what stands out.
    let pale = step(0.35, 1., slow[PATCH] - 0.3 * slow[TONE]) * high * 0.4;
    toward(
        &mut color,
        [0.42, 0.42, 0.34].map(|c| c * (0.5 + 0.5 * tile[3])),
        pale,
    );
    // Little light gets between roots and into knots.
    let shade = 1. - 0.5 * slow[HOLLOW].max(0.) + 0.12 * (-slow[HOLLOW]).max(0.);
    let rings = 1. + 0.22 * ring.clamp(-1., 1.);
    color = color.map(|c| c * shade * rings);
    toward(&mut color, [0.012, 0.009, 0.007], dark);
    // Earth at the foot, first in the cracks.
    let foot = 1. - slow[HEIGHT] / (0.55 * form.radius);
    let earth = step(
        0.,
        1.,
        foot * 0.75 + 0.45 * crack * step(-0.6, 0.6, foot) + 0.2 * slow[PATCH] - 0.15,
    );
    let soil = [0.075, 0.052, 0.034].map(|c| c * (0.55 + 0.45 * tile[3]));
    toward(&mut color, soil, earth * dirt);
    bump = bump.map(|b| b * 1.25);
    for (much, layer, moss, slope) in on_top(crack, 0.3 * near_knot + 0.2 * earth * dirt) {
        if much <= 0. {
            continue;
        }
        let own = [0, 1, 2].map(|i| light(f32::from(layer.color[i]) / 255.));
        // Fresh and yellowish on top, dark in the depth.
        let fresh = 0.55 + 0.6 * much * (0.6 + 0.4 * high) + 0.2 * slow[TONE];
        let mut top = [0, 1, 2].map(|i| own[i] * moss[i] * fresh * shade);
        top[0] *= 1. + 0.35 * slow[PATCH].max(0.);
        toward(&mut color, top, much);
        (0..2).for_each(|i| bump[i] += (slope[i] * 1.3 - bump[i]) * much * 0.8);
        out += much * layer.shell.thickness() * 0.6 * (0.7 + 0.3 * moss[3]);
    }
    (color, bump, out)
}

#[cfg(test)]
mod tests {
    use crate::{Quality, Surface, mesh};
    use std::collections::HashMap;
    use tree_grow::{Limits, Vec3, grow};
    use tree_model::{Kind, Model};

    /// Roots, knots and moss are one skin without holes, and one picture.
    #[test]
    fn a_sculpted_trunk_is_one_piece() {
        let mut model = Model::new("");
        let trunk = model.add(Kind::Branch, "", model.root()).unwrap();
        let g = model.generator_mut(trunk).unwrap();
        g.set_choice("body", "sculpted");
        g.set_choice("texture", "furrowed");
        for (key, value) in [
            ("radius", 0.5),
            ("length", 6.),
            ("angle", 0.),
            ("reach", 1.5),
        ] {
            g.set_number(key, value);
        }
        for kind in [Kind::Knot, Kind::Shell] {
            model.add(kind, "", trunk).unwrap();
        }
        let plant = grow(&model, Limits::default());
        for quality in [Quality::Low, Quality::High] {
            let m = mesh(&model, &plant, quality);
            assert_eq!(m.sections.len(), 1);
            assert_eq!(m.sections[0].surface, Surface::Bark);
            assert!(m.sections[0].texture.is_some());
            let place = |i: u32| m.vertices[i as usize].position;
            let mut edges: HashMap<_, i32> = HashMap::new();
            let mut outwards = 0;
            for t in m.indices.as_chunks::<3>().0 {
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let (a, b) = (place(a).map(f32::to_bits), place(b).map(f32::to_bits));
                    *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
                }
                let [a, b, c] = t.map(|i| Vec3::from(place(i)));
                let normal: Vec3 = t
                    .iter()
                    .map(|i| Vec3::from(m.vertices[*i as usize].normal))
                    .sum();
                outwards += usize::from((b - a).cross(c - a).dot(normal) > 0.);
            }
            // In sharp folds of a coarse one, smooth normals lean over some.
            let least = if quality == Quality::Low { 97 } else { 99 };
            assert!(
                outwards * 100 > m.triangles() * least,
                "{quality:?}: {outwards}"
            );
            // Only the ring under the ground is open.
            for ((a, b), sum) in edges {
                let low = |p: [u32; 3]| f32::from_bits(p[1]) < 0.;
                assert!(sum == 0 || low(a) && low(b), "{quality:?}: a hole");
            }
            // Its roots go under far from the trunk, and not in the air.
            let far = |p: &Vec3| (p.x * p.x + p.z * p.z).sqrt();
            let all = m.vertices.iter().map(|v| Vec3::from(v.position));
            let tip = all.max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
            assert!(far(&tip) > 1.2 && tip.y < 0.05, "{quality:?}: {tip}");
        }
        assert_eq!(
            mesh(&model, &plant, Quality::Low),
            mesh(&model, &plant, Quality::Low)
        );
    }
}
