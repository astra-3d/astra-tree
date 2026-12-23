//! Trunks from one piece: roots and knots are shaped out of the body, and one picture is mixed
//! for each from bark, cracks, dirt, moss and whatever else lies on it.
use crate::graph::{Graph, Spot};
use crate::hollow::{Cave, smooth, wall, weld};
use crate::noise::noise;
use crate::shell::ShellMaker;
use crate::skin::sheet;
use crate::{Mesh, Quality, Vertex};
use std::borrow::Cow;
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use tree_grow::chance::{child, salt, share, signed, wander};
use tree_grow::{Branch, Mark, Mat3, Point, Quat, Vec3};
use tree_model::Generator;
use tree_model::material::Material;
use tree_texture::{Grain, Photo, Texture};

/// How far below the ground it goes, in metres for a trunk that is one metre thick.
const UNDER: f32 = 0.22;
/// Corners around the finest trunk.
const COLUMNS: usize = 768;
/// Places along each side of the net that holds what changes slowly over the bark.
const NET: usize = 257;

pub fn step(low: f32, high: f32, v: f32) -> f32 {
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
    /// Bark goes on over it, and no wood is seen.
    whole: bool,
    /// How many metres it goes in, if it opens the trunk.
    open: Option<f32>,
}
/// Where a thick branch leaves the body, which swells towards it.
struct Limb {
    around: f32,
    height: f32,
    radius: f32,
}
/// Where the bark of an open knot ends, compared to its own size.
const MOUTH: f32 = 0.46;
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
        if self.whole {
            return self.rise * self.half[0] * 2. * step(1.25, 0.1, d);
        }
        // A broad foot, a thick lip, and a dent within it.
        let foot = 0.5 * step(1.6, 0.6, d);
        let lip = 0.75 * libm::expf(-libm::powf((d - 0.52) / 0.24, 2.));
        // An open one has a hole there.
        if self.open.is_some() {
            return self.rise * self.half[0] * 2. * (foot + lip);
        }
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
    /// How far it is wound at each metre, in radians.
    twist: f32,
    /// Its rows have their corners at the same angles, or few triangles would fold over roots.
    still: bool,
    key: u64,
    roots: Vec<Root>,
    knots: Vec<Knot>,
    limbs: Vec<Limb>,
    /// It has no ends: its picture goes on above where it starts below.
    endless: bool,
}
/// The corners of a trunk before they are placed: columns around it and rows up.
struct Grid<'a> {
    form: &'a Form,
    heights: Vec<f32>,
    /// Shares of a turn for each row.
    turns: Vec<Vec<f32>>,
    columns: usize,
}
/// Where places on the bark of a trunk are in its picture.
pub struct Chart {
    heights: Vec<f32>,
    turns: Vec<Vec<f32>>,
}
impl Chart {
    /// Angles may go on over a whole turn, and the picture does as well.
    pub fn uv(&self, angle: f32, height: f32) -> [f32; 2] {
        let last = self.heights.len() - 1;
        let above = self.heights.partition_point(|h| *h <= height);
        let r = above.clamp(1, last) - 1;
        let (low, high) = (self.heights[r], self.heights[r + 1]);
        let s = ((height - low) / (high - low).max(1e-9)).clamp(0., 1.);
        let turn = angle / TAU;
        let (whole, part) = (turn.floor(), turn - turn.floor());
        let across = |row: &[f32]| {
            let c = row.partition_point(|t| *t <= part).max(1) - 1;
            let next = row.get(c + 1).copied().unwrap_or(1.);
            let t = (part - row[c]) / (next - row[c]).max(1e-9);
            (c as f32 + t.clamp(0., 1.)) / row.len() as f32
        };
        let (a, b) = (across(&self.turns[r]), across(&self.turns[r + 1]));
        [whole + a + (b - a) * s, (r as f32 + s) / last as f32]
    }
}
/// The cells that a hollow takes from the grid. Columns may go on over the seam.
struct Hole {
    /// The middle of the hollow, in columns and rows.
    middle: [f32; 2],
    columns: [i32; 2],
    rows: [i32; 2],
}
impl Hole {
    fn has(&self, r: usize, c: usize, columns: usize) -> bool {
        let c = (c as i32 - self.columns[0]).rem_euclid(columns as i32);
        (self.rows[0]..self.rows[1]).contains(&(r as i32)) && c < self.columns[1] - self.columns[0]
    }
    /// Whether two share a corner.
    fn meets(&self, other: &Self, columns: usize) -> bool {
        let [a, b] = [self, other].map(|h| (h.columns[1] - h.columns[0], h.columns[0]));
        let off = (b.1 - a.1).rem_euclid(columns as i32);
        let beside = off <= a.0 || columns as i32 - off <= b.0;
        beside && self.rows[0] <= other.rows[1] && other.rows[0] <= self.rows[1]
    }
}
impl Grid<'_> {
    /// The angle and height at a column and a row, or between them.
    fn place(&self, [c, r]: [f32; 2]) -> (f32, f32) {
        let i = (r.max(0.) as usize).min(self.heights.len() - 2);
        let s = r - i as f32;
        let turn = |row: usize| {
            let first = c.floor();
            let at = |c: i32| {
                let count = self.columns as i32;
                self.turns[row][c.rem_euclid(count) as usize] + c.div_euclid(count) as f32
            };
            let (a, b) = (at(first as i32), at(first as i32 + 1));
            a + (b - a) * (c - first)
        };
        let (a, b) = (turn(i), turn(i + 1));
        let height = self.heights[i] + (self.heights[i + 1] - self.heights[i]) * s;
        ((a + (b - a) * s) * TAU, height)
    }
    fn away(&self, knot: &Knot, at: [f32; 2]) -> f32 {
        let (angle, height) = self.place(at);
        self.form.away(knot, angle, height)
    }
    /// Finds the cells that a hollow takes. There is none where they are too few.
    fn hole(&self, knot: &Knot) -> Option<Hole> {
        /// How far from its middle the grid goes on, compared to its size.
        const EDGE: f32 = 0.72;
        let above = self.heights.iter().position(|h| *h > knot.height)?;
        let below = above.checked_sub(1)?;
        let (low, high) = (self.heights[below], self.heights[above]);
        let row = below as f32 + (knot.height - low) / (high - low).max(1e-9);
        let turn = (knot.around / TAU).rem_euclid(1.);
        let turns = &self.turns[if row - below as f32 > 0.5 {
            above
        } else {
            below
        }];
        let c = turns.iter().rposition(|t| *t <= turn).unwrap_or(0);
        let next = turns.get(c + 1).copied().unwrap_or(1.);
        let column = c as f32 + ((turn - turns[c]) / (next - turns[c]).max(1e-9)).clamp(0., 1.);
        let mut hole = Hole {
            middle: [column, row],
            columns: [column.floor() as i32, column.floor() as i32 + 1],
            rows: [row.floor() as i32, row.floor() as i32 + 1],
        };
        let last = self.heights.len() as i32 - 2;
        // Each side moves out for as long as it is too close.
        loop {
            let ([left, right], [low, high]) = (hole.columns, hole.rows);
            if low < 2 || high > last || right - left > self.columns as i32 / 2 {
                return None;
            }
            let close = |at: &[f32; 2]| self.away(knot, *at) < EDGE;
            let side = |c: i32| (low * 2..=high * 2).any(|r| close(&[c as f32, r as f32 * 0.5]));
            let level = |r: i32| (left * 2..=right * 2).any(|c| close(&[c as f32 * 0.5, r as f32]));
            let grow = [side(left), side(right), level(low), level(high)].map(i32::from);
            if grow == [0; 4] {
                return Some(hole);
            }
            hole.columns = [left - grow[0], right + grow[1]];
            hole.rows = [low - grow[2], high + grow[3]];
        }
    }
    /// Closes a hole of the grid: bark up to the mouth of the hollow, and walls behind it.
    fn fill(
        &self,
        out: &mut Mesh,
        rows: &[Vec<Vertex>],
        (knot, hole): (&Knot, &Hole),
        quality: Quality,
    ) {
        // Its corners, counter-clockwise from outside.
        let ([left, right], [low, high]) = (hole.columns, hole.rows);
        let edge: Vec<[i32; 2]> = ((left..right).map(|c| [c, low]))
            .chain((low..high).map(|r| [right, r]))
            .chain((left + 1..=right).rev().map(|c| [c, high]))
            .chain((low + 1..=high).rev().map(|r| [left, r]))
            .collect();
        let corner = |[c, r]: [i32; 2]| {
            let count = self.columns as i32;
            let mut v = rows[r as usize][c.rem_euclid(count) as usize];
            v.uv[0] += c.div_euclid(count) as f32;
            v
        };
        let around: Vec<Vertex> = edge.iter().map(|at| corner(*at)).collect();
        let (least, walls) = match quality {
            Quality::Cinematic => (96, 48),
            Quality::High => (20, 7),
            Quality::Medium => (14, 5),
            Quality::Low | Quality::Billboard => (8, 3),
        };
        // A few corners more than the grid has there make the mouth round.
        let many = (least as usize).div_ceil(edge.len());
        let ways: Vec<([f32; 2], f32)> = (0..edge.len() * many)
            .map(|i| {
                let (a, b) = (edge[i / many], edge[(i / many + 1) % edge.len()]);
                let t = (i % many) as f32 / many as f32;
                let to = [0, 1].map(|k| a[k] as f32 + (b[k] - a[k]) as f32 * t);
                let (mut near, mut far) = (0., 1.);
                for _ in 0..18 {
                    let t = f32::midpoint(near, far);
                    let at = [0, 1].map(|k| hole.middle[k] + (to[k] - hole.middle[k]) * t);
                    if self.away(knot, at) < MOUTH {
                        near = t;
                    } else {
                        far = t;
                    }
                }
                (to, far)
            })
            .collect();
        let count = (self.heights.len() - 1) as f32;
        let bare = |at: [f32; 2]| Vertex {
            uv: [at[0] / self.columns as f32, at[1] / count],
            ..around[0]
        };
        let steps = (edge.len() / 20).clamp(1 + usize::from(quality >= Quality::High), 24);
        let ring = |k: usize| -> Vec<Vertex> {
            let t = k as f32 / steps as f32;
            let place = ways.iter().map(|(to, mouth)| {
                let share = 1. + (mouth - 1.) * t;
                let at = [0, 1].map(|i| hole.middle[i] + (to[i] - hole.middle[i]) * share);
                let (angle, height) = self.place(at);
                let (position, _, p) = self.form.at(angle, height);
                let mut v = bare(at);
                v.position = position.to_array();
                v.wind[1] = p.swing;
                v
            });
            place.collect()
        };
        let mut rings: Vec<Vec<Vertex>> = (1..=steps).map(ring).collect();
        let opening = &rings[steps - 1];
        let (_, away, p) = self.form.at(knot.around, knot.height);
        // Old wood rots downwards.
        let inward = (-away - p.rotation * Vec3::Z * 0.2).normalize();
        let cave = Cave {
            key: knot.key ^ 9,
            inward: inward * knot.open.unwrap_or(0.),
            rings: walls,
            uneven: 0.3,
        };
        let middle = bare(hole.middle).uv;
        let (walls, end) = cave.rings(opening, |mut v, t| {
            (0..2).for_each(|i| v.uv[i] += (middle[i] - v.uv[i]) * t);
            v
        });
        rings.extend(walls);
        let first = out.vertices.len() as u32;
        let start = out.indices.len();
        wall(out, &rings, end);
        // From each edge of the grid to the corners of the first ring in front of it.
        let own = out.vertices.len() as u32;
        out.vertices.extend(&around);
        let (n, many) = (edge.len() as u32, many as u32);
        for i in 0..n {
            let (a, b) = (own + i, own + (i + 1) % n);
            let ring = |k: u32| first + (i * many + k) % (n * many);
            let half = many / 2;
            for k in 0..many {
                let on = if k < half { a } else { b };
                out.indices.extend([on, ring(k + 1), ring(k)]);
            }
            out.indices.extend([a, b, ring(half)]);
        }
        smooth(out, first, start);
        weld(out, &around);
    }
}

/// How many times as long as it is wide the picture of branches is.
pub const STRIP: f32 = 2.;
/// The share of rows that lie over the first ones, so that the picture can go on.
const OVER: usize = 6;
impl Form {
    /// A piece of a branch for a picture that all branches of a generator wear. It lies level,
    /// with its upper side at the angle 0.
    pub fn strip(key: u64, radius: f32) -> Self {
        let length = TAU * radius * STRIP * (1. + 1. / OVER as f32);
        let point = |x: f32| Point {
            position: Vec3::X * x,
            rotation: Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::Z, Vec3::X)),
            radius,
            ridge: 0.,
            swing: 0.,
        };
        Self {
            spine: vec![point(0.), point(length)],
            length,
            radius,
            ridge: 0.,
            foot: 1.,
            uneven: 0.,
            twist: 0.,
            still: true,
            key,
            roots: Vec::new(),
            knots: Vec::new(),
            limbs: Vec::new(),
            endless: true,
        }
    }
    /// Whether branches of this generator are made this way when they grow from the ground.
    pub fn wanted(g: &Generator) -> bool {
        g.choice("body") == "sculpted"
    }

    pub fn new(
        g: &Generator,
        key: u64,
        (branch, spine): (&Branch, &[Point]),
        quality: Quality,
    ) -> Self {
        let count = branch.ridges.max(1);
        let (reach, high) = (g.number("reach"), g.number("root_height"));
        let mut roots = Vec::new();
        for i in 0..count {
            let key = child(child(key, salt("root")), u64::from(i));
            let even = (i as f32 + 0.32 * signed(key, salt("angle"))) / count as f32;
            let long = 0.45 + 0.55 * share(key, salt("long"));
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
            twist: g.number("winding").to_radians(),
            still: quality <= Quality::Low,
            key,
            roots,
            knots: Vec::new(),
            limbs: Vec::new(),
            endless: false,
        }
    }

    pub fn add_knot(&mut self, g: &Generator, key: u64, place: f32, mark: &Mark) {
        let height = place * self.length;
        let half = [(mark.size.x * 0.5).max(1e-3), (mark.size.y * 0.5).max(1e-3)];
        // Not where two would meet, at the ground, or at the tip.
        let thick = self.point(height).radius;
        let tall = half[0].max(half[1]);
        let free = self.knots.iter().filter(|k| k.open.is_some()).all(|k| {
            let across = apart(mark.around - k.around) * thick;
            let reach = 1.1 * (tall + k.half[0].max(k.half[1]));
            across.abs() > reach || (height - k.height).abs() > reach
        });
        let within = height > 1.1 * tall && height + 1.1 * tall < 0.97 * self.length;
        let deep = (g.number("depth") * mark.size.x).min(1.2 * thick);
        let open = free && within && half[0] < 0.9 * thick && deep > 0.;
        self.knots.push(Knot {
            key,
            around: mark.around,
            height,
            half,
            roll: mark.roll,
            rise: g.number("rise"),
            hole: match g.choice("form") {
                "hollow" => 1.,
                "scar" => 0.45,
                _ => 0.,
            },
            whole: g.choice("form") == "burl",
            open: (open && g.choice("form") == "hollow").then_some(deep),
        });
    }

    /// Lets it swell where a branch leaves it at a place, towards `way`.
    pub fn add_limb(&mut self, place: f32, way: Vec3, radius: f32) {
        let height = place * self.length;
        let p = self.point(height);
        let way = p.rotation.conjugate() * way;
        // Thin ones are smaller than the triangles of the trunk.
        if radius > 0.15 * p.radius && way.truncate().length() > 0.1 {
            self.limbs.push(Limb {
                around: libm::atan2f(way.y, way.x),
                height,
                radius: radius.min(p.radius),
            });
        }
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
        // Roots lie level on the ground, however far the trunk leans.
        let foot = if self.endless {
            0.
        } else {
            step(1.3 * self.foot_height(), 0.25 * self.foot_height(), height)
        };
        if foot > 0. {
            let level = Quat::from_rotation_arc(p.rotation * Vec3::Z, Vec3::Y) * p.rotation;
            p.rotation = p.rotation.slerp(level, foot);
            // As high above the ground as it is said to be.
            p.position.y += (self.spine[0].position.y + height.max(0.) - p.position.y) * foot;
        }
        if height < 0. {
            p.position += p.rotation * Vec3::Z * height;
        }
        p
    }

    /// The distance of the bark from the middle.
    fn radius(&self, angle: f32, height: f32, middle: f32) -> f32 {
        // Everything but roots and knots winds around it on the way up.
        let wound = angle - self.twist * height.max(0.);
        let (sin, cos) = libm::sincosf(wound);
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
                let off = apart(wound - root.angle - bow) / 0.36;
                near = near.max(libm::expf(-off * off));
            }
            let deep = self.ridge * libm::expf(-height.max(0.) / self.foot);
            r *= 1. - 0.45 * deep * (1. - near);
        }
        let soft = self.radius * 0.1;
        for root in &self.roots {
            if height > root.height * 1.8 {
                continue;
            }
            // It comes down in a curve and dives into the ground, where it goes on. One that ran
            // out level would be a flat tongue with an end.
            let t = height / root.height;
            let slope = 1. - (1. - t.min(1.)) * (1. - 0.55 * t.min(1.));
            let far = root.reach + (middle * 0.96 - root.reach) * slope;
            if far <= r * 0.8 {
                continue;
            }
            let along = (far - self.radius) / self.radius;
            let bend = 0.3 * wander(root.key, salt("bend"), along * 1.3 + 2.) * along.clamp(0., 1.);
            let fork = root.side * step(root.from, root.from + self.radius * 1.4, far);
            // Broad where it touches the ground.
            let wide = root.wide * (1.25 + 0.6 * (1. - t.clamp(0., 1.))) / far.max(1e-3);
            let off = apart(angle - root.angle - bend - fork) / wide;
            if off.abs() > 3. {
                continue;
            }
            // Round on top and at its end.
            let own = middle * 0.8 + (far - middle * 0.8) * libm::expf(-off * off);
            // It ends smoothly in the trunk, and not in a crease around it.
            let much = step(1.8, 0.8, t) * step(0.8, 1., far / r);
            r += (soft_max(r, own, soft) - r) * much;
        }
        for limb in &self.limbs {
            // Most of it is under the branch, which it carries.
            let up = (height - limb.height) / limb.radius;
            let up = up / if up > 0. { 1.7 } else { 3. };
            let side = apart(angle - limb.around) * middle / (1.5 * limb.radius);
            let off = up * up + side * side;
            if off < 9. {
                r += 0.4 * limb.radius * libm::expf(-off);
            }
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

    /// How far a place is from the middle of a knot, compared to its size.
    fn away(&self, knot: &Knot, angle: f32, height: f32) -> f32 {
        let far = self.radius(angle, height, self.point(height).radius);
        let [x, y] = knot.local(apart(angle - knot.around) * far, height - knot.height);
        let ragged = noise(knot.key, Vec3::new(x, y, 0.) * 1.6 + Vec3::splat(64.));
        (x * x + y * y).sqrt() * (1. + 0.18 * ragged)
    }

    /// How high up roots shape it.
    fn foot_height(&self) -> f32 {
        let high = self.roots.iter().map(|r| r.height).fold(0., f32::max);
        high.max(0.2 * self.radius)
    }

    /// The way bark runs at a place: up, along roots, and around knots like water around a stone.
    fn flow(&self, angle: f32, height: f32, far: f32, side: Vec3, up: Vec3) -> Vec3 {
        let mut way = [0., 1.];
        for knot in &self.knots {
            let [x, y] = knot.local(apart(angle - knot.around) * far, height - knot.height);
            let d = (x * x + y * y).max(0.5);
            if d > 25. {
                continue;
            }
            way[0] -= 2. * x * y / (d * d);
            way[1] -= (y * y - x * x) / (d * d);
        }
        let up = up.normalize_or(Vec3::Y);
        let flow = side * way[0] + up * way[1].max(0.05);
        flow.normalize_or(up)
    }

    /// Heights from the lowest to the tip with even steps on the bark, along roots as well.
    fn heights(&self, count: usize) -> Vec<f32> {
        if self.endless {
            let last = (count - 1) as f32;
            return (0..count).map(|i| i as f32 / last * self.length).collect();
        }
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
            let (mut all, mut most) = (0., 0_f32);
            for (way, before) in ways.iter().zip(&mut before) {
                let now = self.at(*way, at(i)).0;
                let far = now.distance(*before);
                all += far;
                most = most.max(far);
                *before = now;
            }
            // Long roots need rows as well.
            sums.push(sums[i - 1] + 0.4 * all / ways.len() as f32 + 0.6 * most);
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

    /// Shares of a turn at a height, as far from each other on the bark: closer together where
    /// roots stand out.
    fn turns(&self, height: f32, count: usize) -> Vec<f32> {
        if self.endless {
            return (0..count).map(|k| k as f32 / count as f32).collect();
        }
        const FINE: usize = 720;
        let height = if self.still {
            0.3 * self.foot_height()
        } else {
            // Where roots run out level, rows that turn against each other would fold over.
            height.max(0.15 * self.foot_height())
        };
        let at = |i: usize| self.at(i as f32 / FINE as f32 * TAU, height).0;
        let mut sums = vec![0.];
        let mut before = at(0);
        for i in 1..=FINE {
            let now = at(i % FINE);
            // Some for places between roots, so that rows do not turn much against each other.
            let far = now.distance(before) + 0.35 * TAU * self.radius / FINE as f32;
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

    /// Columns and rows of its triangles.
    fn corners(quality: Quality) -> (usize, usize) {
        match quality {
            Quality::Cinematic => (COLUMNS, 896),
            Quality::High => (64, 38),
            Quality::Medium => (48, 27),
            Quality::Low | Quality::Billboard => (28, 14),
        }
    }
    /// How its picture lies on it.
    pub fn chart(&self, quality: Quality) -> Chart {
        let (columns, rows) = Self::corners(quality);
        let heights = self.heights(rows + 1);
        let turns = in_rows(heights.len(), |r| vec![self.turns(heights[r], columns)]);
        Chart { heights, turns }
    }

    /// The triangles, with the picture's mean colour.
    /// The bark of the finest one has the depth of its picture.
    pub fn mesh(&self, quality: Quality, phase: f32, color: [u8; 3], relief: &Relief) -> Mesh {
        let (columns, count) = Self::corners(quality);
        let color = [color[0], color[1], color[2], 255];
        let Chart { heights, turns } = self.chart(quality);
        let rows: Vec<Vec<Vertex>> = (heights.iter().enumerate())
            .map(|(r, &height)| {
                let turns = &turns[r];
                let row = (0..=columns).map(|c| {
                    let turn = turns[c % columns] * TAU;
                    let (position, _, p) = self.at(turn, height);
                    Vertex {
                        position: position.to_array(),
                        normal: [0.; 3],
                        uv: [c as f32 / columns as f32, r as f32 / count as f32],
                        color,
                        turn: [0.; 2],
                        wind: [0., p.swing, 0., phase],
                    }
                });
                row.collect()
            })
            .collect();
        let mut out = Mesh::default();
        let grid = Grid {
            form: self,
            heights,
            turns,
            columns,
        };
        let mut holes: Vec<(&Knot, Hole)> = Vec::new();
        for knot in self.knots.iter().filter(|k| k.open.is_some()) {
            if let Some(hole) = grid.hole(knot)
                && !holes.iter().any(|h| h.1.meets(&hole, columns))
            {
                holes.push((knot, hole));
            }
        }
        sheet(&mut out, &rows, true, |r, c| {
            !holes.iter().any(|h| h.1.has(r, c, columns))
        });
        for (knot, hole) in &holes {
            grid.fill(&mut out, &rows, (knot, hole), quality);
        }
        if quality == Quality::Cinematic {
            for v in &mut out.vertices {
                let [x, y] = v.uv;
                // Not where it goes into the ground, for roots meet in sharp folds there.
                let low = step(0., 0.12 * self.radius, v.position[1]);
                let much = low * step(1., 0.98, y) * relief.at(x, y);
                v.position = (Vec3::from(v.position) + Vec3::from(v.normal) * much).to_array();
            }
        }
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

/// A picture that repeats, with its height, small enough for the one it is drawn into.
pub struct Tile {
    side: usize,
    /// Its colour compared to its mean, in light, and the roughness.
    color: Vec<[f32; 4]>,
    /// The height from 0 to 1, and the light that gets there.
    height: Vec<[f32; 2]>,
    /// How deep it is, compared to its width.
    pub deep: f32,
}
impl Tile {
    /// The same as [`Tile::new`]. Small ones of our own scans are kept, for trunks are painted
    /// again with every change.
    pub fn kept(photo: Option<&Photo>, halvings: usize) -> Arc<Self> {
        type Kept = Mutex<Vec<(&'static str, usize, Arc<Tile>)>>;
        static KEPT: Kept = Mutex::new(Vec::new());
        const LARGEST: usize = 1024;
        let Some(Photo::Bundled(bundled)) = photo else {
            return Self::new(photo, halvings).into();
        };
        let Cow::Borrowed(name) = bundled.name else {
            return Self::new(photo, halvings).into();
        };
        let find = |all: &[(&str, usize, Arc<Self>)]| {
            let same = all.iter().find(|k| k.0 == name && k.1 == halvings);
            same.map(|k| k.2.clone())
        };
        let lock = || KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(tile) = find(&lock()) {
            return tile;
        }
        let tile = Arc::new(Self::new(photo, halvings));
        let mut kept = lock();
        if tile.side <= LARGEST && find(&kept).is_none() {
            kept.push((name, halvings, tile.clone()));
        }
        tile
    }
    fn new(photo: Option<&Photo>, halvings: usize) -> Self {
        let Some(photo) = photo else {
            return Self {
                side: 1,
                color: vec![[1., 1., 1., 0.9]],
                height: vec![[0.5, 1.]],
                deep: 0.,
            };
        };
        let light = lights();
        let mut side = photo.side();
        let surface = photo.surface_pixels();
        let mut color: Vec<[f32; 4]> = (photo.color_pixels().iter().enumerate())
            .map(|(i, p)| {
                let [r, g, b] = [0, 1, 2].map(|i| light[usize::from(p[i])] / photo.level);
                let rough = surface.as_ref().map_or(0.9, |s| f32::from(s[i][1]) / 255.);
                [r, g, b, rough]
            })
            .collect();
        // Without a scan, what is bright stands out.
        let mut height: Vec<[f32; 2]> = match &surface {
            Some(s) => (s.iter())
                .map(|p| [f32::from(p[3]) / 255., f32::from(p[0]) / 255.])
                .collect(),
            None => (color.iter())
                .map(|c| [((c[0] + c[1] + c[2]) / 5.).min(1.), 1.])
                .collect(),
        };
        for _ in 0..halvings {
            color = half(&color, side);
            height = half(&height, side);
            side /= 2;
        }
        Self {
            side,
            color,
            height,
            deep: photo.deep,
        }
    }
    /// From colours compared to their mean with the roughness, and heights with the light that
    /// gets there. `deep` is in metres.
    pub fn made(side: usize, color: Vec<[f32; 4]>, height: Vec<[f32; 2]>, deep: f32) -> Self {
        Self {
            side,
            color,
            height,
            deep,
        }
    }
    /// One of its pixels, for something that is a metre large.
    pub fn pixel(&self, i: usize) -> Mixed {
        self.found(self.color[i], self.height[i], 1.)
    }
    /// A place on it, in shares, for something that is so many metres large.
    pub fn place(&self, at: [f32; 2], size: f32) -> Mixed {
        self.found(self.color(at), self.height(at), size)
    }
    fn found(&self, [r, g, b, rough]: [f32; 4], [high, open]: [f32; 2], size: f32) -> Mixed {
        Mixed {
            color: [r, g, b],
            rough,
            open,
            high: (high - 0.6) * self.deep * size,
        }
    }
    fn corners(&self, [u, v]: [f32; 2]) -> [(usize, f32); 4] {
        let place = |x: f32| {
            let x = (x - x.floor()) * self.side as f32;
            let i = x as usize;
            (i % self.side, (i + 1) % self.side, x - i as f32)
        };
        let ((x, x1, s), (y, y1, t)) = (place(u), place(-v));
        [
            (y * self.side + x, (1. - s) * (1. - t)),
            (y * self.side + x1, s * (1. - t)),
            (y1 * self.side + x, (1. - s) * t),
            (y1 * self.side + x1, s * t),
        ]
    }
    fn color(&self, at: [f32; 2]) -> [f32; 4] {
        let four = self.corners(at);
        std::array::from_fn(|c| four.iter().map(|(i, part)| self.color[*i][c] * part).sum())
    }
    fn height(&self, at: [f32; 2]) -> [f32; 2] {
        let four = self.corners(at);
        std::array::from_fn(|c| four.iter().map(|(i, part)| self.height[*i][c] * part).sum())
    }
}
fn half<const N: usize>(from: &[[f32; N]], side: usize) -> Vec<[f32; N]> {
    let small = side / 2;
    in_rows(small, |y| {
        let row = (0..small).map(|x| {
            let (x, y) = (x * 2, y * 2);
            std::array::from_fn(|c| {
                (from[y * side + x][c]
                    + from[y * side + x + 1][c]
                    + from[(y + 1) * side + x][c]
                    + from[(y + 1) * side + x + 1][c])
                    / 4.
            })
        });
        row.collect()
    })
}
fn lights() -> [f32; 256] {
    std::array::from_fn(|i| light(i as f32 / 255.))
}
pub fn light(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        libm::powf((v + 0.055) / 1.055, 2.4)
    }
}
pub fn stored(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * libm::powf(v, 1. / 2.4) - 0.055
    }
}

/// What changes slowly over the bark. All of it is a row of numbers, to mix it fast. The first
/// three are the place.
const SLOW: usize = 13;
const HEIGHT: usize = 3;
/// How much lower than its surroundings it is, from -1 to 1.
const HOLLOW: usize = 4;
const TONE: usize = 5;
const PATCH: usize = 6;
/// Metres that the whole picture would be wide and high if all of it were like this place.
const WIDE: usize = 7;
const TALL: usize = 8;
const ANGLE: usize = 9;
/// How far the bark stands out from the middle.
const FAR: usize = 10;
/// Metres that columns of the whole picture would shift to the right on their way up.
const SHIFT: usize = 11;
/// How much the bark looks up.
const UP: usize = 12;

/// What materials ask about a place.
fn spot(slow: &[f32; SLOW]) -> Spot {
    Spot {
        at: Vec3::new(slow[0], slow[1], slow[2]),
        height: slow[HEIGHT],
        angle: slow[ANGLE],
        far: slow[FAR],
        up: slow[UP],
        hollow: slow[HOLLOW],
        part: [0.; 3],
    }
}

/// A piece of bark. Each lies flat and true to scale on its place, so nothing is stretched, and
/// each shows another part of the scan, so nothing repeats.
struct Piece {
    at: Vec3,
    out: Vec3,
    /// To the right and along the bark, seen from outside.
    right: Vec3,
    along: Vec3,
    /// How far it reaches to the sides. It is longer along the bark.
    size: f32,
    /// Where in the scan its middle is, in shares.
    from: [f32; 2],
    scale: f32,
    /// How much lighter, and how much it is of the second bark, from 0 to 1.
    tone: f32,
    second: f32,
}
/// How much longer than wide pieces are.
const LONG: f32 = 1.7;
/// How far a piece reaches, compared to the distance between two.
const REACH: f32 = 1.75;
/// The most pieces that lie over each other.
const DEEP: usize = 7;

struct Net {
    values: Vec<[f32; SLOW]>,
    layers: Vec<Vec<f32>>,
    pieces: Vec<Piece>,
    /// The pieces that reach each cell, nearest first. The end is marked with the largest number.
    over: Vec<[u32; DEEP]>,
}
impl Net {
    fn new(form: &Form, layers: &[Layer], cover: f32) -> Self {
        let heights = form.heights(NET);
        let columns = NET - 1;
        // The place, the way out, how far that is, the angle, and the way up.
        let spots: Vec<(Vec3, Vec3, f32, f32, Vec3)> = in_rows(NET, |r| {
            let turns = form.turns(heights[r], columns);
            let row = (0..NET).map(|c| {
                let turn = turns[c % columns] * TAU;
                let (at, out, p) = form.at(turn, heights[r]);
                let more = 0.004 * form.radius;
                let up = form.at(turn + form.twist * more, heights[r] + more).0 - at;
                (at, out, at.distance(p.position), turn, up)
            });
            row.collect()
        });
        let at = |r: usize, c: usize| spots[r * NET + c % columns].0;
        let around = |r: usize, c: usize| {
            let (left, right) = (at(r, c + columns - 1), at(r, c + 1));
            let (below, above) = (at(r.saturating_sub(1), c), at((r + 1).min(NET - 1), c));
            (right - left, above - below)
        };
        let mut values = vec![[0.; SLOW]; NET * NET];
        let mut scores = vec![vec![0.; NET * NET]; layers.len()];
        let mut ways = Vec::with_capacity(NET * NET);
        for r in 0..NET {
            for c in 0..NET {
                let (here, out, far, turn, rise) = spots[r * NET + c % columns];
                let (side, up) = around(r, c);
                let normal = side.cross(up).normalize_or(out);
                // How far the bark some way to both sides stands out over this place.
                let wide = columns / 22;
                let sides = (at(r, c + columns - wide) + at(r, c + wide)) * 0.5;
                let hollow = (sides - here).dot(normal) / (0.12 * form.radius);
                let n = here / form.radius + Vec3::splat(77.);
                let key = form.key;
                let angle = if c == columns { TAU } else { turn };
                let up_down = if r == 0 || r == NET - 1 { 1. } else { 0.5 };
                values[r * NET + c] = [
                    here.x,
                    here.y,
                    here.z,
                    heights[r],
                    hollow.clamp(-1., 1.),
                    noise(key ^ 13, n * 1.1) + 0.5 * noise(key ^ 14, n * 3.),
                    noise(key ^ 15, n * 2.2) + 0.6 * noise(key ^ 16, n * 5.5),
                    side.length() * 0.5 * columns as f32,
                    up.reject_from_normalized(side.normalize_or(out)).length()
                        * up_down
                        * (NET - 1) as f32,
                    angle,
                    far,
                    up.dot(side.normalize_or(out)) * up_down * (NET - 1) as f32,
                    normal.y,
                ];
                let flow = {
                    // Around the trunk and along it, whatever the picture does.
                    let rise = (rise - normal * rise.dot(normal)).normalize_or(up);
                    form.flow(angle, heights[r], far, rise.cross(normal), rise)
                };
                ways.push((normal, (flow - normal * flow.dot(normal)).normalize_or(up)));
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
        let pieces = Self::lay(form, &values, &ways, cover);
        let over = in_rows(NET, |r| {
            let row = (0..NET).map(|c| {
                let i = r * NET + c;
                let here = Vec3::new(values[i][0], values[i][1], values[i][2]);
                let mut near = [(f32::INFINITY, u32::MAX); DEEP];
                for (k, piece) in pieces.iter().enumerate() {
                    // Some more, for the corners of a cell are not all of it.
                    let far = here.distance(piece.at);
                    if far > piece.size * LONG * 1.2 || ways[i].0.dot(piece.out) < 0.1 {
                        continue;
                    }
                    let far = piece.far(here);
                    if far < 1.25 && far < near[DEEP - 1].0 {
                        near[DEEP - 1] = (far, k as u32);
                        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
                    }
                }
                near.map(|n| n.1)
            });
            row.collect()
        });
        Self {
            values,
            layers: scores,
            pieces,
            over,
        }
    }

    /// Spreads pieces over the bark, close together where it bends.
    fn lay(form: &Form, values: &[[f32; SLOW]], ways: &[(Vec3, Vec3)], cover: f32) -> Vec<Piece> {
        const TRIES: u64 = 9000;
        const MOST: usize = 900;
        let mut pieces: Vec<Piece> = Vec::new();
        for i in 0..TRIES {
            let key = child(form.key ^ 0x5049, i);
            let cell =
                |name: &str| ((share(key, salt(name)) * (NET - 1) as f32) as usize).min(NET - 2);
            let spot = cell("row") * NET + cell("column");
            let v = &values[spot];
            let at = Vec3::new(v[0], v[1], v[2]);
            // Small ones on roots and around knots, where a large one would not fit.
            let mut size = cover * 0.17;
            let foot = if form.endless {
                0.
            } else {
                step(0.75, 0.15, v[HEIGHT] / form.foot_height())
            };
            size *= 1. - 0.45 * foot;
            for knot in &form.knots {
                let side = apart(v[ANGLE] - knot.around) * v[FAR];
                let [x, y] = knot.local(side, v[HEIGHT] - knot.height);
                let near = step(3.2, 1.2, (x * x + y * y).sqrt());
                size += (size.min(knot.half[0] * 0.6) - size) * near;
            }
            let (out, along) = ways[spot];
            let close = |p: &Piece| {
                let d = at - p.at;
                let up = d.dot(along) / LONG;
                let side = (d.length_squared() - up * up * LONG * LONG).max(0.);
                side + up * up < libm::powf(size.min(p.size / REACH), 2.) && p.out.dot(out) > 0.
            };
            if pieces.iter().any(close) {
                continue;
            }
            let roll = 0.07 * signed(key, salt("roll"));
            let right = along.cross(out);
            let along = (along + right * roll).normalize();
            pieces.push(Piece {
                at,
                out,
                right: along.cross(out).normalize(),
                along,
                size: size * REACH,
                from: [share(key, salt("u")), share(key, salt("v"))],
                scale: (0.9 + 0.25 * share(key, salt("scale"))) * (1. - 0.3 * foot),
                tone: 1. + 0.09 * signed(key, salt("tone")),
                second: share(key, salt("second")),
            });
            if pieces.len() == MOST {
                break;
            }
        }
        pieces
    }
}
impl Piece {
    /// Metres from the middle to the right and along, as if the bark were laid out flat.
    fn local(&self, at: Vec3) -> [f32; 2] {
        let d = at - self.at;
        let (x, y) = (d.dot(self.right), d.dot(self.along));
        let flat = (x * x + y * y).sqrt();
        let more = (d.length() / flat.max(1e-6)).min(1.6);
        [x * more, y * more]
    }
    /// 0 in the middle, 1 at its edge.
    fn far(&self, at: Vec3) -> f32 {
        let [x, y] = self.local(at);
        (x * x + y * y / (LONG * LONG)).sqrt() / self.size
    }
}

/// Fills rows side by side. The order is the same as one by one.
pub fn in_rows<T: Send>(rows: usize, row: impl Fn(usize) -> Vec<T> + Sync) -> Vec<T> {
    const MOST: usize = 16;
    // Cores differ in speed and rows in work, so whoever is done takes the next few.
    const PARTS: usize = 64;
    let few = rows.div_ceil(PARTS).max(1);
    let next = AtomicUsize::new(0);
    let cores = std::thread::available_parallelism().map_or(8, |n| n.get());
    let (row, next) = (&row, &next);
    let mut parts: Vec<(usize, Vec<T>)> = std::thread::scope(|scope| {
        let work = move || {
            let mut own = Vec::new();
            loop {
                let part = next.fetch_add(1, Ordering::Relaxed);
                let from = part * few;
                if from >= rows {
                    return own;
                }
                let range = from..(from + few).min(rows);
                own.push((part, range.flat_map(row).collect()));
            }
        };
        let threads: Vec<_> = (0..cores.min(MOST)).map(|_| scope.spawn(work)).collect();
        let mut all = Vec::new();
        for thread in threads {
            match thread.join() {
                Ok(own) => all.extend(own),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        all
    });
    parts.sort_unstable_by_key(|p| p.0);
    let mut out = Vec::with_capacity(parts.iter().map(|p| p.1.len()).sum());
    parts.into_iter().for_each(|(_, part)| out.extend(part));
    out
}

/// A pixel before its relief: its colour in light and its roughness, the light that gets there,
/// and how far it stands out in metres.
#[derive(Clone, Copy)]
pub struct Mixed {
    pub color: [f32; 3],
    pub rough: f32,
    pub open: f32,
    pub high: f32,
}
impl Mixed {
    /// Between this one at 0 and the other at 1.
    pub fn toward(&self, to: &Self, part: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * part;
        Self {
            color: [0, 1, 2].map(|i| mix(self.color[i], to.color[i])),
            rough: mix(self.rough, to.rough),
            open: mix(self.open, to.open),
            high: mix(self.high, to.high),
        }
    }
}

/// What pixels are mixed from.
struct Palette<'a> {
    form: &'a Form,
    net: Net,
    /// The bark, and another that shows here and there.
    barks: [Arc<Tile>; 2],
    second: f32,
    layers: &'a [Layer],
    tops: Vec<Arc<Tile>>,
    base: [f32; 3],
    /// Metres that one picture of bark covers.
    cover: f32,
    relief: f32,
    dirt: f32,
    /// What it wears in place of its barks.
    graph: Option<Graph>,
}
/// Metres that a picture of moss covers.
const MOSS: f32 = 0.55;

/// How far bark stands out, in metres, for corners of a picture.
pub struct Relief {
    side: usize,
    high: Vec<f32>,
}
impl Relief {
    /// `u` and `v` go from 0 to 1, the second one up.
    pub fn at(&self, u: f32, v: f32) -> f32 {
        let place = |x: f32, count: usize| ((x * count as f32) as usize).min(count - 1);
        let row = place(1. - v, self.high.len() / self.side);
        self.high[row * self.side + place(u.fract(), self.side)]
    }
}

/// How much higher than wide a trunk is that gets a slender picture.
const SLENDER: f32 = 2.5;

/// Mixes the picture of a body. `color` is what the bark has on average.
pub fn paint(
    form: &Form,
    (g, material): (&Generator, Option<&Material>),
    layers: &[Layer],
    color: [u8; 4],
    quality: Quality,
) -> (Texture, Relief) {
    let side: usize = match quality {
        Quality::Cinematic => 4096,
        // The same picture, which files hold once.
        Quality::High | Quality::Medium => 2048,
        Quality::Low | Quality::Billboard => 1024,
    };
    let cover = TAU * form.radius / g.number("tiling").max(0.1);
    let net = Net::new(form, layers, cover);
    let middle = net.values[NET / 2 * NET + NET / 2];
    // Slender trunks get a picture that is four times as high as wide, with as many pixels, or
    // bark would be blurred along them.
    let (side, tall) = if form.endless {
        (side / 2, side / 2)
    } else if middle[TALL] > SLENDER * middle[WIDE] {
        (side / 2, side * 2)
    } else {
        (side, side)
    };
    let rows = if form.endless {
        tall + tall / OVER
    } else {
        tall
    };
    let halvings = |photo: Option<&Photo>, metres: f32| {
        let pixels = photo.map_or(1., |p| p.side() as f32) / metres * middle[TALL] / rows as f32;
        (0..4)
            .take_while(|i| pixels > 1.6 * (1 << i) as f32)
            .count()
    };
    let tile =
        |photo: Option<Photo>, metres| Tile::kept(photo.as_ref(), halvings(photo.as_ref(), metres));
    let own = g.texture();
    let mut graph = material.map(|m| {
        let about = (form.key, cover, form.radius, form.endless);
        Graph::new(
            &m.order(),
            own.as_ref(),
            |photo, metres| tile(Some(photo), metres),
            about,
        )
    });
    if let Some(graph) = &mut graph {
        let corners: Vec<Spot> = net.values.iter().map(spot).collect();
        graph.prepare(&corners, middle[WIDE].max(middle[TALL]) / (NET - 1) as f32);
    }
    let second = tree_texture::find(g.choice("second"));
    let palette = Palette {
        form,
        net,
        second: if second.is_some() {
            g.number("second_share")
        } else {
            0.
        },
        barks: [tile(g.texture(), cover), tile(second, cover)],
        tops: (layers.iter())
            .map(|l| tile(l.photo.clone(), MOSS))
            .collect(),
        layers,
        base: [0, 1, 2].map(|i| light(f32::from(color[i]) / 255.)),
        cover,
        relief: g.number("relief"),
        dirt: if form.endless { 0. } else { g.number("dirt") },
        graph,
    };
    let mut mixed: Vec<Mixed> = in_rows(rows, |y| {
        let v = 1. - (y as f32 + 0.5) / rows as f32;
        (0..side)
            .map(|x| palette.mix((x as f32 + 0.5) / side as f32, v))
            .collect()
    });
    if form.endless {
        join(&mut mixed, side);
    }
    let high: Vec<f32> = mixed.iter().map(|m| m.high).collect();
    // What lies lower than its surroundings gets less light, near and far.
    let pixel = middle[TALL] / rows as f32;
    let around = [0.006, 0.03].map(|metres| {
        let far = ((metres / pixel) as usize).max(1);
        (blurred(&high, side, far, form.endless), far as f32 * pixel)
    });
    let shade = |i: usize| {
        let near = |k: usize| (around[k].0[i] - high[i]) / around[k].1;
        let open = (1. - 0.9 * near(0).max(0.)) * (1. - 1.1 * near(1).max(0.));
        let edge = near(0).min(0.).abs().min(0.5);
        (open.clamp(0.08, 1.), edge)
    };
    let finished: Vec<[f32; 3]> = in_rows(tall, |y| {
        let row = (0..side).map(|x| {
            let i = y * side + x;
            let (open, edge) = shade(i);
            // Cracks collect dust, and edges are rubbed pale.
            let tone = (0.3 + 0.7 * open) * (1. + 0.55 * edge);
            mixed[i].color.map(|c| c * tone)
        });
        row.collect()
    });
    // The mean, and how bright the brightest are.
    let mut sum = [0_f64; 3];
    for c in &finished {
        (0..3).for_each(|i| sum[i] += f64::from(c[i]));
    }
    let mean = sum.map(|s| ((s / finished.len() as f64) as f32).max(1e-4));
    const BRIGHT: f32 = 5.;
    let table: Vec<u8> = (0..=4096)
        .map(|i| (stored(i as f32 / 4096.) * 255.).round() as u8)
        .collect();
    let normal = in_rows(tall, |y| {
        let net = |x: usize| {
            let row = (tall - 1 - y) * (NET - 1) / tall;
            &palette.net.values[row * NET + x * (NET - 1) / side]
        };
        let row = (0..side).map(|x| {
            let at = |x: usize, y: usize| high[y * side + x];
            let slow = net(x);
            // Metres that this pixel is wide and high.
            let (wide, long) = (slow[WIDE] / side as f32, slow[TALL] / rows as f32);
            let dx = at((x + 1) % side, y) - at((x + side - 1) % side, y);
            let dy = if form.endless {
                at(x, (y + tall - 1) % tall) - at(x, (y + 1) % tall)
            } else {
                at(x, y.saturating_sub(1)) - at(x, (y + 1).min(tall - 1))
            };
            let slope = |d: f32, size: f32| (d / (2. * size.max(1e-5))).clamp(-3., 3.);
            // Up on the bark is not quite up in the picture.
            let across = slope(dx, wide);
            let shift = slow[SHIFT] / rows as f32;
            let along = slope(dy - across * 2. * shift, long);
            let n = Vec3::new(-across, -along, 1.);
            let n = n.normalize_or(Vec3::Z) * 127.5 + Vec3::splat(127.5);
            [n.x as u8, n.y as u8, n.z as u8, 255]
        });
        row.collect()
    });
    let (low, top) = (high.iter()).fold((f32::MAX, f32::MIN), |(a, b), h| (a.min(*h), b.max(*h)));
    let range = (top - low).max(1e-6);
    let surface = in_rows(tall, |y| {
        let row = (0..side).map(|x| {
            let i = y * side + x;
            let open = shade(i).0 * mixed[i].open;
            [open, mixed[i].rough, 0., (high[i] - low) / range]
                .map(|v| (v.clamp(0., 1.) * 255.).round() as u8)
        });
        row.collect()
    });
    let color = (finished.iter())
        .map(|c| {
            let [r, g, b] = [0, 1, 2]
                .map(|i| table[(c[i] / mean[i] / BRIGHT * 4096.).clamp(0., 4096.) as usize]);
            [r, g, b, 255]
        })
        .collect();
    let mean = mean.map(|m| (stored(m.min(1.)) * 255.).round() as u8);
    // The finest trunk has its relief in the mesh, and nothing has to look as if it had.
    let deep = if quality == Quality::Cinematic && !form.endless {
        0.
    } else {
        range / middle[WIDE]
    };
    let mut texture = Texture::made(
        "trunk",
        side,
        [color, normal, surface],
        (mean, 1. / BRIGHT),
        deep,
    );
    // Seen from close by, pixels of more than this many metres are a blur.
    const SHARP: f32 = 0.0006;
    const GRAIN: f32 = 0.5;
    if let Some(Photo::Bundled(scan)) = &own
        && middle[WIDE] / side as f32 > SHARP
    {
        texture.grain = Some(Grain {
            scan,
            // Whole ones around it, or there would be a seam.
            repeats: [(middle[WIDE] / GRAIN).round().max(1.), middle[TALL] / GRAIN],
        });
    }
    // As fine as the corners that it moves.
    let high = if quality == Quality::Cinematic {
        blurred(&high, side, side / COLUMNS / 2, false)
    } else {
        high
    };
    (texture, Relief { side, high })
}

/// The mean of the pixels up to `far` away to all sides. It goes on around the trunk.
pub fn blurred(from: &[f32], side: usize, far: usize, endless: bool) -> Vec<f32> {
    let part = 1. / (2 * far + 1) as f32;
    let once = |from: &[f32], side: usize, around: bool| -> Vec<f32> {
        // Each row becomes a column, so the second time brings them back.
        let tall = from.len() / side;
        let rows = in_rows(tall, |y| {
            let row = &from[y * side..][..side];
            let at = |x: isize| {
                let x = if around {
                    x.rem_euclid(side as isize)
                } else {
                    x.clamp(0, side as isize - 1)
                };
                row[x as usize]
            };
            let far = far as isize;
            let mut sum: f32 = (-far..=far).map(at).sum();
            (0..side as isize)
                .map(|x| {
                    let mean = sum * part;
                    sum += at(x + far + 1) - at(x - far);
                    mean
                })
                .collect()
        });
        in_rows(side, |x| (0..tall).map(|y| rows[y * side + x]).collect())
    };
    once(&once(from, side, true), from.len() / side, endless)
}

/// Lays the rows that go beyond the upper end over the first ones below. Of both, what stands
/// out more is seen, as with pieces.
fn join(mixed: &mut Vec<Mixed>, side: usize) {
    let more = mixed.len() / side - side;
    let deep = mixed.iter().map(|m| m.high.abs()).fold(1e-6, f32::max);
    for k in 0..more {
        // Rows are counted from the top, so those beyond the end come first.
        let share = (k as f32 + 0.5) / more as f32;
        for x in 0..side {
            let own = (more + side - 1 - k) * side + x;
            let other = mixed[(more - 1 - k) * side + x];
            let to = &mut mixed[own];
            let lead = (share * 2. - 1.) * 1.3 + (to.high - other.high) / deep;
            let part = step(-0.12, 0.12, lead);
            let mix = |a: f32, b: f32| b + (a - b) * part;
            *to = Mixed {
                color: [0, 1, 2].map(|i| mix(to.color[i], other.color[i])),
                rough: mix(to.rough, other.rough),
                open: mix(to.open, other.open),
                high: mix(to.high, other.high),
            };
        }
    }
    mixed.drain(..more * side);
}

impl Palette<'_> {
    /// Lays the pieces over one place, each from the scan that `of` says and as many metres
    /// large. Colours are compared to the mean of the scan. With the place of each piece on a
    /// picture of moss, and how much of it is seen.
    fn lay<'t>(
        &self,
        cell: usize,
        at: Vec3,
        of: impl Fn(&Piece) -> (&'t Tile, f32),
    ) -> (Mixed, [([f32; 2], f32); DEEP]) {
        const SOFT: f32 = 0.16;
        // Of all pieces here, the one that stands out most covers the others.
        let ragged = noise(
            self.form.key ^ 21,
            at * (9. / self.cover) + Vec3::splat(500.),
        );
        let mut found = [(0., 0_usize, [0.; 2], 0., 0.); DEEP];
        let mut count = 0;
        let mut best = f32::MIN;
        for &k in &self.net.over[cell] {
            let Some(piece) = self.net.pieces.get(k as usize) else {
                break;
            };
            let [x, y] = piece.local(at);
            let far = (x * x + y * y / (LONG * LONG)).sqrt() / piece.size;
            if far >= 1. && count > 0 {
                continue;
            }
            // Even its highest place would lie under another.
            let least = 2.2 * (1. - far) + 0.1 * ragged;
            if least + 0.9 + SOFT < best {
                continue;
            }
            let (bark, cover) = of(piece);
            let size = cover * piece.scale;
            let place = [x / size + piece.from[0], y / size + piece.from[1]];
            let [high, open] = bark.height(place);
            let score = least + 0.9 * high;
            best = best.max(score);
            found[count] = (score, k as usize, place, high, open);
            count += 1;
        }
        let mut out = Mixed {
            color: [0.; 3],
            rough: 0.,
            open: 0.,
            high: 0.,
        };
        let mut total = 0.;
        let mut spots = [([0.; 2], 0.); DEEP];
        for (n, &(score, k, place, up, light)) in found[..count].iter().enumerate() {
            let part = (score - best + SOFT).max(0.);
            if part == 0. {
                continue;
            }
            let piece = &self.net.pieces[k];
            let (bark, cover) = of(piece);
            let size = cover * piece.scale;
            let seen = bark.color(place);
            (0..3).for_each(|i| out.color[i] += seen[i] * piece.tone * part);
            out.rough += seen[3] * part;
            out.open += light * part;
            // The middle of what scans hold is about as high everywhere.
            out.high += (up - 0.6) * bark.deep * size * part;
            total += part;
            let turn = [
                (place[0] - piece.from[0]) * size / MOSS + piece.from[1],
                (place[1] - piece.from[1]) * size / MOSS + piece.from[0],
            ];
            spots[n] = (turn, part);
        }
        let total = f32::max(total, 1e-6);
        out.color = out.color.map(|c| c / total);
        out.rough /= total;
        out.open /= total;
        out.high /= total;
        (out, spots)
    }
    /// Mixes one place from all layers.
    fn mix(&self, u: f32, v: f32) -> Mixed {
        let (column, line) = (u * (NET - 1) as f32, v * (NET - 1) as f32);
        let (c, r) = ((column as usize).min(NET - 2), (line as usize).min(NET - 2));
        let (s, t) = (column - c as f32, line - r as f32);
        let corners = [
            (r * NET + c, (1. - s) * (1. - t)),
            (r * NET + c + 1, s * (1. - t)),
            ((r + 1) * NET + c, (1. - s) * t),
            ((r + 1) * NET + c + 1, s * t),
        ];
        let mut slow = [0.; SLOW];
        for (i, part) in corners {
            (0..SLOW).for_each(|k| slow[k] += self.net.values[i][k] * part);
        }
        let at = Vec3::new(slow[0], slow[1], slow[2]);
        let toward = |color: &mut [f32; 3], to: [f32; 3], much: f32| {
            (0..3).for_each(|i| color[i] += (to[i] - color[i]) * much.clamp(0., 1.));
        };

        let nearest = corners.iter().max_by(|a, b| a.1.total_cmp(&b.1));
        let nearest = nearest.map_or(0, |n| n.0);
        // Where the pieces lie, which is where moss lies too.
        let own = |piece: &Piece| {
            let second = usize::from(piece.second < self.second);
            (&*self.barks[second], self.cover)
        };
        let mut spots = [([0.; 2], 0.); DEEP];
        let bark = if let Some(graph) = &self.graph {
            if !self.layers.is_empty() {
                spots = self.lay(nearest, at, own).1;
            }
            graph.mix(&spot(&slow), &corners, |tile, size| {
                self.lay(nearest, at, |_| (tile, size)).0
            })
        } else {
            let (mut bark, on) = self.lay(nearest, at, own);
            spots = on;
            bark.high *= DEPTH * self.relief;
            (0..3).for_each(|i| bark.color[i] *= self.base[i]);
            bark
        };
        let total = spots.iter().map(|s| s.1).sum::<f32>().max(1e-6);
        let Mixed {
            color,
            mut rough,
            mut open,
            mut high,
        } = bark;
        let tone = 1. + 0.16 * slow[TONE];
        let mut color = color.map(|c| c * tone);
        let warm = 1. + 0.07 * slow[PATCH];
        color[0] *= warm;
        color[2] /= warm;

        // Bare wood in rings within knots, with a dark middle.
        let mut near_knot = 0_f32;
        for knot in &self.form.knots {
            let up = slow[HEIGHT] - knot.height;
            if up.abs() > knot.half[0].max(knot.half[1]) * 2.5 {
                continue;
            }
            let [x, y] = knot.local(apart(slow[ANGLE] - knot.around) * slow[FAR], up);
            let uneven = noise(knot.key, Vec3::new(x, y, 0.) * 1.6 + Vec3::splat(64.));
            let d = (x * x + y * y).sqrt() * (1. + 0.18 * uneven);
            near_knot = near_knot.max(step(1.7, 0.8, d));
            if knot.whole {
                continue;
            }
            // Bark ends where it stands lower than the wood.
            let size = (knot.half[0] / 0.1).min(2.);
            let end = if knot.open.is_some() { 0.53 } else { 0.62 };
            let inside = step(-0.06, 0.1, end - d - high / (0.05 * size) * 0.12);
            if inside <= 0. {
                continue;
            }
            let fine = noise(
                knot.key ^ 3,
                Vec3::new(x * 9., y * 9., 0.) + Vec3::splat(300.),
            );
            let angle = libm::atan2f(y, x);
            let split = noise(
                knot.key ^ 4,
                Vec3::new(angle * 3.5, d * 1.5, 0.) + Vec3::splat(200.),
            );
            // Fibres run to the middle, and grey patches are where rain gets.
            let fibre = noise(
                knot.key ^ 5,
                Vec3::new(angle * 9. + 1.5 * fine, d * 7., 0.) + Vec3::splat(400.),
            );
            let grain = noise(
                knot.key ^ 6,
                Vec3::new(x * 38., y * 38., 0.) + Vec3::splat(500.),
            );
            let rings = libm::sinf(d * 34. + 2.5 * uneven + 0.8 * fine);
            let mut crack = step(0.32, 0.6, split) * step(0.1, 0.3, d);
            let mut hole = step(0.4, 0.14, d + 0.06 * fine) * (0.5 + 0.5 * knot.hole);
            let mut rings = rings;
            if knot.open.is_some() {
                // Light gets in only so far.
                let t = 1. - (d / MOUTH).min(1.);
                hole = 1. - libm::expf(-3.4 * t);
                rings *= step(0.8 * MOUTH, MOUTH, d);
                crack *= 0.5;
            }
            let tone = 0.8 + 0.22 * rings + 0.3 * fine + 0.22 * fibre + 0.35 * grain;
            let grey = (0.45 + 0.8 * uneven).clamp(0., 1.);
            let wood = [[0.115, 0.1], [0.076, 0.084], [0.047, 0.069]]
                .map(|[fresh, old]| (fresh + (old - fresh) * grey) * tone.max(0.15));
            toward(&mut color, wood, inside);
            toward(
                &mut color,
                [0.012, 0.009, 0.007],
                (hole + 0.8 * crack) * inside,
            );
            let level = (0.0022 * rings + 0.002 * fine + 0.0008 * fibre + 0.0012 * grain
                - 0.008 * crack
                - 0.03 * if knot.open.is_some() { 0. } else { hole })
                * size;
            high += (level - 0.004 * size - high) * inside;
            rough += (0.75 - rough) * inside;
            open += (1. - 0.75 * hole - open) * inside;
        }

        let deep = match &self.graph {
            Some(graph) => graph.deep(),
            None => self.barks[0].deep * self.cover * DEPTH * self.relief,
        };
        let deep = deep.max(0.006);
        let crumbs = noise(self.form.key ^ 22, at * 70. + Vec3::splat(900.));
        // Little light gets between roots.
        let shade = 1. - 0.45 * slow[HOLLOW].max(0.) + 0.1 * (-slow[HOLLOW]).max(0.);
        color = color.map(|c| c * shade);
        // Earth fills the bark at the foot from its lowest places.
        let foot = 1. - slow[HEIGHT] / (0.6 * self.form.radius);
        let level = deep * (foot * 0.9 + 0.35 * slow[PATCH] + 0.12 * crumbs - 0.75);
        let earth =
            step(-0.1 * deep, 0.12 * deep, level - high) * self.dirt * step(-0.4, 0.1, foot);
        let soil = [0.085, 0.058, 0.038].map(|c| c * (0.8 + 0.5 * crumbs));
        toward(&mut color, soil, earth);
        high += (level - high).max(0.) * earth;
        rough += (0.97 - rough) * earth;

        for (i, layer) in self.layers.iter().enumerate() {
            let from = &self.net.layers[i];
            let much: f32 = corners.iter().map(|(i, part)| from[*i] * part).sum();
            if much < -2.5 {
                continue;
            }
            let (mut seen, mut lump, mut light) = ([0.; 4], 0., 0.);
            for (place, part) in spots.iter().filter(|s| s.1 > 0.) {
                let c = self.tops[i].color(*place);
                let [h, o] = self.tops[i].height(*place);
                (0..4).for_each(|k| seen[k] += c[k] * part / total);
                lump += h * part / total;
                light += o * part / total;
            }
            // Moss has a level like water has: it fills cracks and hollows, and leaves ridges.
            let level = deep
                * (0.42 * much.clamp(-2., 1.6) + 0.55 * slow[HOLLOW] + 0.3 * slow[PATCH] - 0.42
                    + 0.35 * near_knot * slow[PATCH].max(0.));
            let thick = layer.shell.thickness();
            let top = level + (lump - 0.5) * (thick * 0.7 + 0.35 * deep) + crumbs * 0.0015;
            // Cushions are never thicker than they should be.
            let over = (top - high) / thick;
            let top = if over > 0. {
                high + thick * over / (1. + over)
            } else {
                top
            };
            let lies = step(0., 0.1 * deep, top - high);
            if lies <= 0. {
                continue;
            }
            let own = [0, 1, 2].map(|k| self::light(f32::from(layer.color[k]) / 255.));
            // Fresh and yellowish on its cushions, brown and thin at its edges.
            let thickness = step(0., 0.9 * thick, top - high);
            let fresh = (0.4 + 0.6 * thickness) * (0.65 + 0.7 * lump) + 0.12 * slow[TONE];
            let mut moss = [0, 1, 2].map(|k| own[k] * seen[k] * fresh * shade);
            moss[0] *= 1. + 0.35 * (1. - thickness) + 0.25 * slow[PATCH].max(0.);
            toward(&mut color, moss, lies);
            high += (top.max(high) - high) * lies;
            rough += (seen[3].max(0.85) - rough) * lies;
            open += (light - open) * lies;
        }
        Mixed {
            color,
            rough,
            open,
            high,
        }
    }
}
/// Scans of bark are of young trees, and old ones have deeper cracks.
pub const DEPTH: f32 = 2.6;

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
        // One hollow over the seam of the grid, and more to all sides.
        let hollow = model.add(Kind::Knot, "", trunk).unwrap();
        let g = model.generator_mut(hollow).unwrap();
        g.set_choice("form", "hollow");
        for (key, value) in [("count", 6.), ("size", 0.35), ("first", 0.4), ("last", 0.8)] {
            g.set_number(key, value);
        }
        let plant = grow(&model, Limits::default());
        for quality in [Quality::Low, Quality::High] {
            let m = mesh(&model, &plant, quality);
            assert_eq!(m.sections.len(), 1);
            assert_eq!(m.sections[0].surface, Surface::Bark);
            assert!(m.sections[0].texture.is_some());
            let place = |i: u32| m.vertices[i as usize].position;
            let mut edges: HashMap<_, i32> = HashMap::new();
            let (mut outwards, mut seen) = (0, 0);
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
                // What goes into the ground has a sharp fold there.
                if a.y.min(b.y).min(c.y) > 0. {
                    seen += 1;
                    outwards += usize::from((b - a).cross(c - a).dot(normal) > 0.);
                }
            }
            // In sharp folds of a coarse one, smooth normals lean over some.
            let least = if quality == Quality::Low { 97 } else { 99 };
            assert!(
                outwards * 100 > seen * least,
                "{quality:?}: {outwards} of {seen}"
            );
            // Only the ring under the ground is open.
            for ((a, b), sum) in edges {
                let low = |p: [u32; 3]| f32::from_bits(p[1]) < 0.;
                assert!(sum == 0 || low(a) && low(b), "{quality:?}: a hole");
            }
            // Its roots go under far from the trunk, and not in the air. The top may lean as far.
            let far = |p: &Vec3| (p.x * p.x + p.z * p.z).sqrt();
            let all = m.vertices.iter().map(|v| Vec3::from(v.position));
            let foot = all.filter(|p| p.y < 1.);
            let tip = foot.max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
            assert!(far(&tip) > 1.2 && tip.y < 0.05, "{quality:?}: {tip}");
        }
        assert_eq!(
            mesh(&model, &plant, Quality::Low),
            mesh(&model, &plant, Quality::Low)
        );
    }
}
