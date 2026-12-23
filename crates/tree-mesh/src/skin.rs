//! The bark of a branch as it was meshed, for what sits on it.
//!
//! At a low quality a round trunk has few sides, so what follows the ideal circle would float
//! above some places and vanish under others. Everything here asks for the triangles instead.
use crate::bark::{Bark, Lay, around};
use crate::sculpt::{Chart, Form};
use crate::{Mesh, Quality, Vertex};
use std::f32::consts::TAU;
use tree_grow::{Branch, Point, Vec3};

/// The rings of a branch.
pub struct Skin {
    /// The points that the mesh kept, with their places from 0 to 1.
    pub rings: Vec<(f32, Point)>,
    pub sides: usize,
    pub length: f32,
    ridges: u32,
    tiling: f32,
    /// How long a picture of bark is that goes once around the base.
    square: f32,
    /// What a sculpted trunk has instead of rings.
    form: Option<Form>,
    /// How a picture that goes around once lies on it.
    lay: Option<Lay>,
}
/// A place on bark.
#[derive(Clone, Copy)]
pub struct Spot {
    pub position: Vec3,
    /// Away from the branch.
    pub out: Vec3,
    /// Towards its tip.
    pub along: Vec3,
    /// How far the bark is from the middle.
    pub radius: f32,
    pub swing: f32,
    /// Where it is on the bark's texture.
    pub uv: [f32; 2],
    /// How often that repeats around the branch.
    pub tiling: f32,
}
impl Skin {
    pub fn new(bark: &Bark, branch: &Branch, spine: &[Point]) -> Self {
        let mut keep = Vec::new();
        bark.simplify(branch, spine, &mut keep);
        let last = (spine.len() - 1) as f32;
        Self {
            rings: keep.iter().map(|&i| (i as f32 / last, spine[i])).collect(),
            sides: bark.sides,
            length: branch.length,
            ridges: branch.ridges,
            tiling: bark.tiling,
            square: TAU * branch.radius / bark.shape,
            form: None,
            lay: bark.lay(branch, spine),
        }
    }
    /// The skin of a sculpted trunk.
    pub fn on(mut self, form: Form) -> Self {
        self.form = Some(form);
        self
    }
    /// How its picture lies on a sculpted trunk, which has one of its own.
    pub fn chart(&self, quality: Quality) -> Option<Chart> {
        self.form.as_ref().map(|f| f.chart(quality))
    }
    /// How much bark repeats over a length of one radius of the tip.
    pub fn turns(&self) -> f32 {
        self.tip().radius / self.square * self.tiling
    }
    /// The last ring, which a cap closes.
    pub fn tip(&self) -> Point {
        self.rings[self.rings.len() - 1].1
    }
    /// A corner of a ring.
    pub fn corner(&self, p: &Point, side: usize) -> Vec3 {
        let angle = (side % self.sides) as f32 / self.sides as f32 * TAU;
        let (out, radius) = around(p, self.ridges, angle);
        p.position + out * radius
    }
    /// The bark at a place from 0 at the base to 1 at the tip, at an angle around it.
    pub fn at(&self, place: f32, angle: f32) -> Spot {
        let place = place.clamp(0., 1.);
        let next = (self.rings.iter().position(|r| r.0 >= place)).unwrap_or(1);
        let next = next.clamp(1, self.rings.len() - 1);
        let ((from, a), (to, b)) = (self.rings[next - 1], self.rings[next]);
        let t = ((place - from) / (to - from).max(1e-9)).clamp(0., 1.);
        let x = (angle / TAU).rem_euclid(1.) * self.sides as f32;
        let side = (x as usize).min(self.sides - 1);
        let s = x - side as f32;
        let on = |p: &Point| {
            self.corner(p, side)
                .lerp(self.corner(p, side + 1), s.clamp(0., 1.))
        };
        let position = on(&a).lerp(on(&b), t);
        let middle = a.position.lerp(b.position, t);
        let along = (b.position - a.position).normalize_or(a.rotation * Vec3::Z);
        let position = match &self.form {
            Some(form) => form.at(angle, place * self.length).0,
            None => position,
        };
        let away = position - middle;
        let away = away - along * away.dot(along);
        Spot {
            position,
            out: away.normalize_or(a.rotation * Vec3::X),
            along,
            tiling: self.tiling,
            radius: away.length(),
            swing: a.swing + (b.swing - a.swing) * t,
            // Not brought back into one turn, or a knot across the seam would tear.
            uv: match &self.lay {
                Some(lay) => {
                    let last = lay.along.len() - 1;
                    let x = place * last as f32;
                    let i = (x as usize).min(last - 1);
                    let (a, b) = (lay.along[i], lay.along[i + 1]);
                    [angle / TAU - lay.up, a + (b - a) * (x - i as f32)]
                }
                None => [
                    angle / TAU * self.tiling,
                    place * self.length / self.square * self.tiling,
                ],
            },
        }
    }
}

/// Adds a grid of corners with smooth normals. Its triangles face outwards if rows go up and
/// columns go around counter-clockwise, seen from above. A `closed` one has the first column
/// again as its last. Cells that `shown` refuses are left out, with corners nobody uses.
pub fn sheet(
    out: &mut Mesh,
    rows: &[Vec<Vertex>],
    closed: bool,
    shown: impl Fn(usize, usize) -> bool,
) {
    let columns = rows[0].len();
    let at = |r: usize, c: usize| Vec3::from(rows[r][c].position);
    let mut normals = vec![Vec3::ZERO; rows.len() * columns];
    let mut names = vec![u32::MAX; normals.len()];
    let mut faces = Vec::new();
    for r in 0..rows.len() - 1 {
        for c in 0..columns - 1 {
            if !shown(r, c) {
                continue;
            }
            for t in [[(0, 0), (0, 1), (1, 1)], [(0, 0), (1, 1), (1, 0)]] {
                let t = t.map(|(y, x)| (r + y, c + x));
                let [p, q, s] = t.map(|(r, c)| at(r, c));
                let face = (q - p).cross(s - p);
                if face == Vec3::ZERO {
                    continue;
                }
                for (r, c) in t {
                    normals[r * columns + c] += face;
                    // Both ends of a closed row are one place.
                    if closed && c == 0 {
                        normals[(r + 1) * columns - 1] += face;
                    } else if closed && c == columns - 1 {
                        normals[r * columns] += face;
                    }
                }
                faces.push(t.map(|(r, c)| r * columns + c));
            }
        }
    }
    for i in faces.into_iter().flatten() {
        if names[i] == u32::MAX {
            names[i] = out.vertices.len() as u32;
            let v = rows[i / columns][i % columns];
            // A normal that is set already is what the corner should lean to.
            let wish = Vec3::from(v.normal);
            let own = normals[i].normalize_or(wish.normalize_or(Vec3::Y));
            let normal = own.lerp(wish.normalize_or(own), wish.length().min(1.));
            out.vertices.push(Vertex {
                normal: normal.normalize_or(own).to_array(),
                ..v
            });
        }
        out.indices.push(names[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh;
    use tree_grow::{Limits, Shape, grow};
    use tree_model::{Kind, Model};

    /// Whatever the quality is, a place on the skin lies on the triangles of the bark.
    #[test]
    fn places_lie_on_the_bark_that_is_drawn() {
        let mut model = Model::new("");
        let id = model.add(Kind::Branch, "", model.root()).unwrap();
        let g = model.generator_mut(id).unwrap();
        for (key, value) in [
            ("radius", 0.3),
            ("length", 4.),
            ("ridges", 0.4),
            ("flare", 1.),
        ] {
            g.set_number(key, value);
        }
        let plant = grow(&model, Limits::default());
        let Shape::Branch(branch) = plant.parts[0].shape else {
            panic!()
        };
        for quality in [Quality::Low, Quality::High] {
            let bark = Bark::new(&model.generators()[1], quality);
            let skin = Skin::new(&bark, &branch, plant.spine(&plant.parts[0]));
            let drawn = mesh(&model, &plant, quality);
            for i in 0..60 {
                let spot = skin.at(i as f32 / 59., i as f32 * 0.7);
                let gap = drawn.indices.chunks(3).map(|t| {
                    let [a, b, c] =
                        [t[0], t[1], t[2]].map(|i| Vec3::from(drawn.vertices[i as usize].position));
                    let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
                    let inside = [(a, b), (b, c), (c, a)]
                        .iter()
                        .all(|(p, q)| (*q - *p).cross(spot.position - *p).dot(n) > -1e-3);
                    let off = (spot.position - a).dot(n).abs();
                    if inside { off } else { f32::INFINITY }
                });
                let gap = gap.fold(f32::INFINITY, f32::min);
                // Between four corners that are not in one plane there is some room.
                assert!(gap < 0.02, "{quality:?} {i}: {gap}");
            }
        }
    }
}
