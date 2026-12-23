//! Collars: where a branch leaves its parent, it widens in a curve and its bark runs out on that of
//! the parent, along its own cracks. It goes on in the picture of the branch, so there is no seam
//! where it starts. If the two have different bark, that of the parent runs up on the branch.
use crate::noise::noise;
use crate::sculpt::Chart;
use crate::skin::{Skin, Spot};
use crate::{Quality, Vertex};
use std::f32::consts::TAU;
use tree_grow::{Part, Point, Quat, Vec3};

/// The bark that a branch grows from.
pub struct Ground<'a> {
    pub skin: &'a Skin,
    /// The parent where the branch grows, and which place that is.
    pub on: Point,
    pub place: f32,
    /// How the picture lies on it, if the skin does not know.
    pub chart: Option<&'a Chart>,
    /// Whether it is a trunk. Seams on those are seen most.
    pub trunk: bool,
}
impl Ground<'_> {
    /// The bark under or over a place.
    fn under(&self, p: Vec3) -> Spot {
        self.find(p).0
    }
    /// Where the bark under or over a place is in the picture.
    fn uv(&self, p: Vec3) -> [f32; 2] {
        let (on, place, angle) = self.find(p);
        match self.chart {
            Some(chart) => chart.uv(angle, place * self.skin.length),
            None => on.uv,
        }
    }
    /// The bark there, its place along the parent and the angle around it.
    fn find(&self, p: Vec3) -> (Spot, f32, f32) {
        let off = self.on.rotation.conjugate() * (p - self.on.position);
        let mut place = self.place + off.z / self.skin.length;
        let mut angle = libm::atan2f(off.y, off.x);
        let mut on = self.skin.at(place, angle);
        // The parent may bend, and is drawn with fewer points than it has.
        for _ in 0..3 {
            let off = p - on.position;
            let side = on.along.cross(on.out);
            // Inside of it, a step to the side is a larger turn.
            let far = (on.radius + off.dot(on.out)).max(0.3 * on.radius);
            angle += libm::atan2f(off.dot(side), far.max(1e-5));
            place = (place + off.dot(on.along) / self.skin.length).clamp(0., 1.);
            on = self.skin.at(place, angle);
        }
        (on, place, angle)
    }
    fn normal(&self, p: Vec3, reach: f32) -> Vec3 {
        let on = self.under(p);
        let side = on.along.cross(on.out);
        let at = |by: Vec3| self.under(on.position + by * reach).position;
        let across = at(side) - at(-side);
        let up = at(on.along) - at(-on.along);
        let normal = across.cross(up).normalize_or(on.out);
        if normal.dot(on.out) > 0.2 {
            normal
        } else {
            on.out
        }
    }
}

/// Where one side of a branch comes out of its parent.
struct Root {
    angle: f32,
    place: f32,
    corner: Spot,
    /// Along the bark of the parent, and how far the collar goes there.
    away: Vec3,
    reach: f32,
    /// How far its foot is under the bark.
    sunk: f32,
}
impl Root {
    fn foot(&self, ground: &Ground) -> Spot {
        ground.under(self.corner.position + self.away * self.reach)
    }
}

/// How many rows a collar has, if a branch as thick as this gets one.
fn rows(radius: f32, trunk: bool, quality: Quality) -> Option<usize> {
    let (least, rows) = match quality {
        Quality::Cinematic => (0.01, 8),
        Quality::High if trunk && radius < 0.06 => (0.015, 2),
        Quality::High if trunk => (0.06, 3),
        Quality::High => (0.06, 2),
        Quality::Medium if trunk => (0.03, 1),
        Quality::Medium => (0.06, 1),
        Quality::Low | Quality::Billboard => return None,
    };
    (radius >= least).then_some(rows)
}

/// How much of a collar has ended at a share of its way up. It travels as a negative flutter,
/// which nothing else has: only bark that is higher in its picture than this is there.
fn fade(s: f32) -> f32 {
    ((s - 0.3) / 0.7).max(0.)
}

/// What a collar wears.
#[derive(Clone, Copy)]
pub enum Wears {
    /// The bark of the parent, which runs up on a branch that has another.
    Parent([u8; 4]),
    /// The bark of the branch, which widens and runs out on a parent that has the same.
    Branch([u8; 4]),
}

/// The rows of a collar from the bark of the parent up to that of the branch, or None where
/// there is no room for one. `wide` is how far it reaches on both, in radii.
pub fn collar(
    ground: &Ground,
    (own, sides, radius): (&Skin, usize, f32),
    part: &Part,
    (wide, wears): (f32, Wears),
    quality: Quality,
) -> Option<Vec<Vec<Vertex>>> {
    let count = rows(radius, ground.trunk, quality)?;
    // Few sides would make a tent of it. Twice as many still lie on those of the branch.
    let sides = if sides < 5 { 2 * sides } else { sides };
    let wide = wide * radius;
    // Not at the end of the parent, where nothing is around the branch.
    let margin = 2. * radius / ground.skin.length;
    if wide <= 0. || ground.place + margin > 1. {
        return None;
    }
    let step = 0.15 * radius / own.length;
    let mut roots = Vec::with_capacity(sides);
    for side in 0..sides {
        let angle = side as f32 / sides as f32 * TAU;
        let above = |t: f32| {
            let p = own.at(t, angle).position;
            let on = ground.under(p);
            (p - on.position).dot(on.out)
        };
        // Where this side of the branch comes out of the parent.
        let mut t = 0.;
        while above(t) < 0. {
            t += step;
            // Of a short stub, most is inside.
            if t > 0.9 {
                return None;
            }
        }
        let (mut low, mut high) = ((t - step).max(0.), t);
        for _ in 0..8 {
            let t = f32::midpoint(low, high);
            if above(t) < 0. {
                low = t;
            } else {
                high = t;
            }
        }
        let corner = own.at(high, angle);
        let normal = ground.normal(corner.position, 0.2 * radius);
        let away = corner.out - normal * corner.out.dot(normal);
        roots.push(Root {
            angle,
            place: high,
            corner,
            away: away.normalize_or(corner.out),
            reach: wide,
            sunk: 0.05 * radius,
        });
    }
    // Not across a groove of the parent, where its edge would hang in the air.
    for _ in 0..3 {
        let feet: Vec<Vec3> = (roots.iter()).map(|r| r.foot(ground).position).collect();
        let mut hangs = vec![false; sides];
        for i in 0..sides {
            let next = (i + 1) % sides;
            for t in [0.25, 0.5, 0.75] {
                let p = feet[i].lerp(feet[next], t);
                let on = ground.under(p);
                if (p - on.position).dot(on.out) > 0.14 * radius {
                    (hangs[i], hangs[next]) = (true, true);
                }
            }
            let root = &roots[i];
            let off = feet[i] - root.corner.position - root.away * root.reach;
            hangs[i] |= off.length() > 0.35 * root.reach;
        }
        for (root, _) in roots.iter_mut().zip(hangs).filter(|r| r.1) {
            root.reach *= 0.6;
        }
    }
    // Nor much narrower on one side than on the next, or the bark between is torn askew.
    for i in (0..sides).chain(0..sides) {
        let next = (i + 1) % sides;
        roots[next].reach = roots[next].reach.min(roots[i].reach * 1.6);
    }
    for i in (0..sides).rev().chain((0..sides).rev()) {
        let next = (i + 1) % sides;
        roots[i].reach = roots[i].reach.min(roots[next].reach * 1.6);
    }
    // What still hangs goes into the bark. Without a foot, there would be a hard edge again.
    let feet: Vec<Vec3> = (roots.iter()).map(|r| r.foot(ground).position).collect();
    for i in 0..sides {
        let next = (i + 1) % sides;
        let gap = |t: f32| {
            let p = feet[i].lerp(feet[next], t);
            let on = ground.under(p);
            (p - on.position).dot(on.out)
        };
        let gap = [0.25, 0.5, 0.75].map(gap).into_iter().fold(0., f32::max);
        for side in [i, next] {
            roots[side].sunk = roots[side].sunk.max(gap.min(0.4 * radius));
        }
    }
    let color = match wears {
        Wears::Parent(color) => color,
        Wears::Branch(color) => {
            return Some(flare(
                ground,
                (own, &roots, radius),
                part,
                (wide, color),
                quality,
            ));
        }
    };
    let mut out = vec![Vec::with_capacity(sides + 1); count + 1];
    for side in 0..=sides {
        let root = &roots[side % sides];
        let (corner, high) = (root.corner, root.place);
        // The last corner is the first one again, with the other end of the bark.
        let angle = if side == sides { TAU } else { root.angle };
        let foot = root.foot(ground);
        // A little under both, as neither is as round as it should be.
        let foot_normal = ground.normal(foot.position, 0.2 * radius);
        let from = foot.position - foot_normal * root.sunk;
        // Bark ends at another height on every side.
        let (sin, cos) = libm::sincosf(root.angle);
        let ragged = noise(
            part.key ^ 41,
            Vec3::new(cos, sin, 0.) * 3.7 + Vec3::splat(50.),
        );
        let climb = wide * (1.4 + 0.7 * ragged).max(0.7);
        let top = (high + climb / own.length).min(0.97);
        let to = own.at(top, angle);
        // It takes what the picture has under the branch, but not up to the middle of that,
        // where all sides meet.
        let most = root.reach + 0.75 * radius;
        // It is on the branch after this share of its way, and follows it from there. One that
        // came down later would stand off where it ends.
        const DOWN: f32 = 0.6;
        // Just over its bark, where a shader lets this end along its cracks.
        let on = |t: f32| {
            let p = own.at(high + (top - high) * t, angle);
            p.position + p.out * (0.015 * radius)
        };
        let down = on(0.4);
        let curve = |s: f32| {
            if s > DOWN {
                return on(0.4 + 0.6 * (s - DOWN) / (1. - DOWN));
            }
            let s = s / DOWN;
            let (a, b, c) = ((1. - s) * (1. - s), 2. * s * (1. - s), s * s);
            from * a + corner.position * b + down * c
        };
        let at = |row: usize| curve(row as f32 / count as f32);
        let whole: f32 = (0..count).map(|row| at(row).distance(at(row + 1))).sum();
        // Evenly, or its end would show a single place.
        let pace = (most / whole.max(1e-6)).min(1.);
        let (mut before, mut long) = (from, 0.);
        for (row, out) in out.iter_mut().enumerate() {
            let s = row as f32 / count as f32;
            let lean = Quat::from_rotation_arc(foot_normal, to.out);
            let normal = Quat::IDENTITY.slerp(lean, s) * foot_normal;
            let position = at(row);
            long += position.distance(before);
            before = position;
            let back = long * pace;
            out.push(Vertex {
                position: position.to_array(),
                normal: normal.to_array(),
                uv: ground.uv(foot.position - root.away * back),
                color,
                turn: [0.; 2],
                wind: [
                    0.,
                    foot.swing + (to.swing - foot.swing) * s,
                    -fade(s),
                    part.phase,
                ],
            });
        }
    }
    Some(out)
}

/// The foot of a branch, which widens and runs out on the bark of the parent. Its picture goes on
/// from that of the branch, so nothing shows where it starts.
fn flare(
    ground: &Ground,
    (own, roots, radius): (&Skin, &[Root], f32),
    part: &Part,
    (wide, color): (f32, [u8; 4]),
    quality: Quality,
) -> Vec<Vec<Vertex>> {
    let mut out = vec![Vec::new(); 4];
    for side in 0..=roots.len() {
        let root = &roots[side % roots.len()];
        let angle = if side == roots.len() { TAU } else { root.angle };
        let top = (root.place + 0.9 * wide / own.length).min(0.95);
        let to = own.at(top, angle);
        // On the bark of the parent, a bit over it.
        let lies = |far: f32| {
            let on = ground.under(root.corner.position + root.away * root.reach * far);
            let normal = ground.normal(on.position, 0.2 * radius);
            (on.position + normal * (0.04 * radius), normal, on.swing)
        };
        let (edge, mid) = (lies(1.7), lies(0.9));
        let bend = mid.0 * 0.25 + root.corner.position * 0.5 + to.position * 0.25;
        let between = (mid.1 + to.out).normalize_or(to.out);
        let rows = [
            (edge.0, edge.1, edge.2, 1.),
            (mid.0, mid.1, mid.2, 0.3),
            (bend, between, (mid.2 + to.swing) * 0.5, 0.),
            (to.position - to.out * (0.01 * radius), to.out, to.swing, 0.),
        ];
        // How much of the picture a metre along the branch is.
        const NEAR: f32 = 0.02;
        let ahead = own.at(top + NEAR, angle);
        let pace = (ahead.uv[1] - to.uv[1]) / (NEAR * own.length);
        let (mut before, mut v) = (rows[3].0, to.uv[1]);
        for (out, (position, normal, swing, ended)) in out.iter_mut().zip(rows).rev() {
            v -= position.distance(before) * pace;
            before = position;
            out.push(Vertex {
                position: position.to_array(),
                normal: normal.to_array(),
                uv: [to.uv[0], v],
                color,
                turn: [0.; 2],
                wind: [0., swing, -ended, part.phase],
            });
        }
    }
    // One row less where nobody looks as closely.
    if !ground.trunk && quality <= Quality::High {
        out.remove(1);
    }
    out
}
