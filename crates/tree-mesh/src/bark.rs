//! The skin of branches: rings around their points.
use crate::paint::Paint;
use crate::sculpt::STRIP;
use crate::{Mesh, Quality, Vertex};
use std::f32::consts::TAU;
use tree_grow::chance::{child, salt, share};
use tree_grow::{Branch, Part, Point, Vec3};
use tree_model::Generator;

/// Where bark is at an angle around a point: the direction away from the middle, and how far.
pub fn around(p: &Point, ridges: u32, angle: f32) -> (Vec3, f32) {
    let (sin, cos) = libm::sincosf(angle);
    let wave = libm::cosf(angle * ridges as f32);
    let radius = p.radius * (1. - p.ridge * (0.5 - 0.5 * wave));
    (p.rotation * Vec3::new(cos, sin, 0.), radius)
}

/// The settings of a generator for its bark.
pub struct Bark {
    pub sides: usize,
    slack: f32,
    pub tiling: f32,
    /// Its picture, width compared to height.
    pub shape: f32,
    pub blend: f32,
    /// How much darker than its colour is what it is painted with, if a picture goes around it
    /// once.
    strip: Option<[f32; 3]>,
}
/// Where a picture that goes around once lies on a branch.
pub struct Lay {
    /// Its upper side, as a share of a turn.
    pub up: f32,
    /// How far along the picture each point of the spine is.
    pub along: Vec<f32>,
}
impl Bark {
    /// Wears a picture that was painted for all branches of a generator.
    pub fn wearing(mut self, strip: Option<[f32; 3]>) -> Self {
        if strip.is_some() {
            self.tiling = 1.;
            self.strip = strip;
        }
        self
    }
    /// The colour of a corner.
    pub fn color(&self, paint: &Paint, key: u64) -> [u8; 4] {
        let [r, g, b, a] = paint.tint(key);
        let [x, y, z] = self.strip.unwrap_or([1.; 3]);
        let byte = |c: u8, share: f32| (f32::from(c) * share).round().min(255.) as u8;
        [byte(r, x), byte(g, y), byte(b, z), a]
    }
    /// Bark gets finer where a branch gets thinner, so it is as long as it is wide everywhere.
    pub fn lay(&self, branch: &Branch, spine: &[Point]) -> Option<Lay> {
        self.strip?;
        // Not all branches start at the same place of the picture.
        let start = branch.length * 7.31;
        let mut at = start - start.floor();
        let along = (spine.iter().enumerate())
            .map(|(i, p)| {
                let now = at;
                // Those of a drawn limb are not all as far from each other.
                let next = spine.get(i + 1).unwrap_or(p);
                let step = p.position.distance(next.position);
                at += step / (TAU * p.radius.max(0.3 * branch.radius) * STRIP);
                now
            })
            .collect();
        let up = spine[spine.len() / 4].rotation.inverse() * Vec3::Y;
        Some(Lay {
            up: libm::atan2f(up.y, up.x) / TAU,
            along,
        })
    }
    pub fn new(g: &Generator, quality: Quality) -> Self {
        let sides = (g.number("sides") * quality.sides()).round() as usize;
        Self {
            sides: sides.max(3),
            slack: quality.slack() / g.number("detail").max(0.1),
            // A whole number of times, or there is a seam.
            tiling: g.number("tiling").round().max(1.),
            shape: g.texture().map_or(1., |t| t.wide),
            blend: g.number("blend"),
            strip: None,
        }
    }

    /// Leaves out points that lie on the line between others, or nearly so (Douglas and
    /// Peucker). What counts is how far the surface would move.
    pub fn simplify(&self, branch: &Branch, spine: &[Point], keep: &mut Vec<usize>) {
        let tolerance = (0.06 * branch.radius + 0.0012 * branch.length) * self.slack;
        keep.clear();
        keep.push(0);
        let mut open = vec![(0, spine.len() - 1)];
        while let Some((a, b)) = open.pop() {
            let mut worst = (0., 0);
            for i in a + 1..b {
                let t = (i - a) as f32 / (b - a) as f32;
                let middle = spine[a].position.lerp(spine[b].position, t);
                let radius = spine[a].radius + (spine[b].radius - spine[a].radius) * t;
                let off = spine[i].position.distance(middle) + (spine[i].radius - radius).abs();
                if off > worst.0 {
                    worst = (off, i);
                }
            }
            if worst.0 > tolerance {
                // The first half is looked at first, so `keep` stays in order.
                open.push((worst.1, b));
                open.push((a, worst.1));
            } else {
                keep.push(b);
            }
        }
    }

    /// Adds a branch. `on` is its parent at the place where it grows, and `keep` the points
    /// that `simplify` chose. Something else closes the end of an `open` one.
    pub fn add(
        &self,
        (out, inside): (&mut Mesh, &mut Mesh),
        paint: &Paint,
        (part, branch): (&Part, &Branch),
        (spine, keep): (&[Point], &[usize]),
        (on, open): (Option<Point>, bool),
    ) {
        let sides = self.sides;
        let color = self.color(paint, part.key);
        let lay = self.lay(branch, spine);
        // Close to the parent, normals become those of the parent, which hides the seam.
        let reach = self.blend * branch.radius;
        let joint = on.filter(|_| reach > 0.).map(|on| {
            let axis = on.rotation * Vec3::Z;
            move |place: Vec3, normal: Vec3| {
                let off = place - on.position;
                let out = off - axis * off.dot(axis);
                let gap = (out.length() - on.radius) / reach;
                let share = (1. - gap).clamp(0., 1.);
                normal.lerp(out.normalize_or(normal), share * share)
            }
        });
        let around = TAU * branch.radius;
        let step = branch.length / (spine.len() - 1) as f32;
        let first = out.vertices.len() as u32;
        for (ring, &i) in keep.iter().enumerate() {
            let p = &spine[i];
            // How much thinner it becomes tilts the normals towards the tip.
            let (a, b) = (
                keep[ring.saturating_sub(1)],
                keep[(ring + 1).min(keep.len() - 1)],
            );
            let slope = (spine[a].radius - spine[b].radius) / ((b - a).max(1) as f32 * step);
            let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| p.rotation * v);
            // Bark that is as wide as it is high at the base.
            let v = match &lay {
                Some(lay) => lay.along[i],
                None => i as f32 * step / around * self.tiling * self.shape,
            };
            let start = lay.as_ref().map_or(0., |l| l.up);
            for side in 0..=sides {
                let u = side as f32 / sides as f32;
                // The last corner is the first one again, with the other end of the bark.
                let angle = if side == sides { 0. } else { u * TAU };
                let (sin, cos) = libm::sincosf(angle);
                let wave = angle * branch.ridges as f32;
                let (ridge_sin, ridge_cos) = libm::sincosf(wave);
                let radius = p.radius * (1. - p.ridge * (0.5 - 0.5 * ridge_cos));
                // How much the radius changes around the branch turns the normals sideways.
                let turn = -p.radius * p.ridge * 0.5 * ridge_sin * branch.ridges as f32;
                let out_from = x * cos + y * sin;
                let sideways = y * cos - x * sin;
                let normal = out_from * radius - sideways * turn + z * (slope * radius);
                let place = p.position + out_from * radius;
                let mut normal = normal.normalize_or(out_from);
                if let Some(joint) = &joint {
                    normal = joint(place, normal).normalize_or(out_from);
                }
                out.vertices.push(Vertex {
                    position: place.to_array(),
                    normal: normal.to_array(),
                    uv: [u * self.tiling - start, v],
                    color,
                    turn: [0.; 2],
                    wind: [0., p.swing, 0., part.phase],
                });
            }
        }
        let row = sides as u32 + 1;
        for ring in 0..keep.len() as u32 - 1 {
            for side in 0..sides as u32 {
                let a = first + ring * row + side;
                let (b, c, d) = (a + 1, a + row, a + row + 1);
                out.indices.extend([a, b, d, a, d, c]);
            }
        }
        if open {
            return;
        }
        let ring = out.vertices[out.vertices.len() - (sides + 1)..].to_vec();
        let tip = spine[spine.len() - 1];
        if branch.broken {
            // On thin ones nobody would see more than the end.
            if self.sides < 5 {
                self.close(inside, &ring, tip, paint.wood());
            } else {
                splinter(inside, &ring, tip, (part.key, paint.wood()));
            }
        } else {
            self.close(out, &ring, tip, color);
        }
    }

    /// Closes the end of a branch with this last ring, whose last corner is the first again.
    fn close(&self, out: &mut Mesh, ring: &[Vertex], tip: Point, color: [u8; 4]) {
        let sides = self.sides as u32;
        let normal = (tip.rotation * Vec3::Z).to_array();
        let first = out.vertices.len() as u32;
        // Corners of its own, as its normals are others.
        for (i, on) in ring.iter().take(self.sides).enumerate() {
            let (sin, cos) = libm::sincosf(i as f32 / sides as f32 * TAU);
            out.vertices.push(Vertex {
                normal,
                uv: [0.5 + 0.5 * cos, 0.5 + 0.5 * sin],
                color,
                ..*on
            });
        }
        for i in 1..sides - 1 {
            out.indices.extend([first, first + i, first + i + 1]);
        }
    }
}

/// Closes the end of a broken branch with splinters of wood around a hollow middle. `ring` are
/// the corners of the bark there, the last of them the first one again.
fn splinter(out: &mut Mesh, ring: &[Vertex], tip: Point, (key, wood): (u64, [u8; 4])) {
    let axis = tip.rotation * Vec3::Z;
    let r = tip.radius;
    // Two for each side, as teeth that wide would look like a crown.
    let mut rim: Vec<(Vec3, Vertex)> = Vec::new();
    for w in ring.windows(2) {
        let [a, b] = [w[0], w[1]].map(|v| Vec3::from(v.position));
        rim.push((a, w[0]));
        rim.push((a.midpoint(b), w[0]));
    }
    let many = rim.len();
    let chance = |i: usize, what: &str| share(child(key, i as u64), salt(what));
    // Wood tears along one side, which stands higher.
    let high = chance(0, "torn") * TAU;
    let peaks: Vec<Vec3> = (0..many)
        .map(|i| {
            let middle = rim[i].0.midpoint(rim[(i + 1) % many].0);
            let turn = i as f32 / many as f32 * TAU - high;
            let side = 0.5 + 0.5 * libm::cosf(turn);
            let long = chance(i, "splinter");
            let height = r * (0.12 + 0.5 * side * side + 1.1 * long * long * long);
            let inwards = 0.72 + 0.22 * chance(i, "splinter in");
            tip.position + (middle - tip.position) * inwards + axis * height
        })
        .collect();
    let deep = tip.position - axis * (0.25 * r);
    let mut face = |corners: [(Vec3, f32); 3], like: Vertex| {
        let [a, b, c] = corners.map(|c| c.0);
        let normal = (b - a).cross(c - a).normalize_or(axis);
        let first = out.vertices.len() as u32;
        for (place, light) in corners {
            let off = place - tip.position;
            let turn = libm::atan2f(
                off.dot(tip.rotation * Vec3::Y),
                off.dot(tip.rotation * Vec3::X),
            );
            let tone = |v: u8| (f32::from(v) * light).min(255.) as u8;
            out.vertices.push(Vertex {
                position: place.to_array(),
                normal: normal.to_array(),
                // Its grain runs along the branch.
                uv: [turn / TAU, off.dot(axis) / (r * TAU)],
                color: [tone(wood[0]), tone(wood[1]), tone(wood[2]), 255],
                ..like
            });
        }
        out.indices.extend([first, first + 1, first + 2]);
    };
    for i in 0..many {
        let next = (i + 1) % many;
        let ((a, like), (b, _)) = (rim[i], rim[next]);
        let light = 0.85 + 0.3 * chance(i, "splinter light");
        face([(a, 0.55), (b, 0.55), (peaks[i], light)], like);
        face([(b, 0.55), (peaks[next], light), (peaks[i], light)], like);
        face([(peaks[i], light), (peaks[next], light), (deep, 0.4)], like);
    }
}
