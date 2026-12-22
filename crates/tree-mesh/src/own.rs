//! Meshes that people bring along, on every place where the plant has one.
use crate::paint::Paint;
use crate::{Mesh, Quality, Vertex};
use std::collections::BTreeMap;
use tree_grow::{Item, Part, Vec2, Vec3};
use tree_model::Generator;

/// A mesh with fewer triangles is never made simpler.
const FEW: usize = 24;

/// A corner: its place, normal, and place in a texture.
type Point = (Vec3, Vec3, Vec2);

/// What own meshes of a generator are made of.
pub struct OwnMaker {
    points: Vec<Point>,
    faces: Vec<[u32; 3]>,
    flutter: f32,
}
impl OwnMaker {
    pub fn new(g: &Generator, quality: Quality) -> Self {
        let (points, faces) = match &g.form {
            Some(form) => {
                let points = (form.points.iter().zip(&form.normals).zip(&form.uvs))
                    .map(|((p, n), uv)| (Vec3::from(*p), Vec3::from(*n), Vec2::from(*uv)));
                (points.collect(), form.faces.clone())
            }
            None => cube(),
        };
        let cells = match quality {
            Quality::Billboard | Quality::Low => Some(4.),
            Quality::Medium => Some(9.),
            _ => None,
        };
        let (points, faces) = match cells {
            Some(cells) if faces.len() > FEW => simpler(&points, &faces, cells),
            _ => (points, faces),
        };
        Self {
            points,
            faces,
            flutter: g.number("flutter"),
        }
    }

    pub fn add(&self, out: &mut Mesh, paint: &Paint, part: &Part, item: &Item) {
        let first = out.vertices.len() as u32;
        let color = paint.tint(part.key);
        // Up in the file is where the part grows to.
        let turn = |v: Vec3| item.rotation * Vec3::new(v.x, -v.z, v.y);
        for (place, normal, uv) in &self.points {
            out.vertices.push(Vertex {
                position: (item.position + turn(*place) * item.size).to_array(),
                normal: turn(*normal).to_array(),
                uv: uv.to_array(),
                color,
                turn: [0.; 2],
                wind: [
                    0.,
                    item.swing,
                    self.flutter * item.size * place.length().min(1.),
                    part.phase,
                ],
            });
        }
        out.indices
            .extend(self.faces.iter().flatten().map(|i| first + i));
    }
}

/// Stands in until there is a file.
fn cube() -> (Vec<Point>, Vec<[u32; 3]>) {
    let mut points = Vec::new();
    let mut faces = Vec::new();
    for normal in [Vec3::X, Vec3::Y, Vec3::Z, -Vec3::X, -Vec3::Y, -Vec3::Z] {
        let right = Vec3::new(normal.y, normal.z, normal.x);
        let up = normal.cross(right);
        let first = points.len() as u32;
        for (x, y) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let place = normal * 0.5 + right * (x - 0.5) + up * (y - 0.5) + Vec3::Y * 0.5;
            points.push((place, normal, Vec2::new(x, y)));
        }
        faces.extend([[0, 1, 2], [0, 2, 3]].map(|f| f.map(|i| first + i)));
    }
    (points, faces)
}

/// Draws all corners within a cell together. Triangles that vanish by this are left out.
fn simpler(points: &[Point], faces: &[[u32; 3]], cells: f32) -> (Vec<Point>, Vec<[u32; 3]>) {
    let mut names: BTreeMap<[i32; 3], u32> = BTreeMap::new();
    let mut sums: Vec<(Point, f32)> = Vec::new();
    let of: Vec<u32> = (points.iter())
        .map(|(place, normal, uv)| {
            let cell = (*place * cells).round().to_array().map(|v| v as i32);
            let name = *names.entry(cell).or_insert(sums.len() as u32);
            if name as usize == sums.len() {
                // Places in a texture cannot be mixed across a seam, so the first one stays.
                sums.push(((Vec3::ZERO, Vec3::ZERO, *uv), 0.));
            }
            let (sum, count) = &mut sums[name as usize];
            sum.0 += *place;
            sum.1 += *normal;
            *count += 1.;
            name
        })
        .collect();
    let points = (sums.into_iter())
        .map(|((place, normal, uv), count)| (place / count, normal.normalize_or(Vec3::Y), uv));
    let mut seen = std::collections::BTreeSet::new();
    let faces = (faces.iter().map(|f| f.map(|i| of[i as usize])))
        .filter(|[a, b, c]| a != b && b != c && c != a)
        .filter(|f| {
            // The same triangle from any of its corners.
            let start = (0..3).min_by_key(|&i| f[i]).unwrap_or(0);
            seen.insert([f[start], f[(start + 1) % 3], f[(start + 2) % 3]])
        });
    (points.collect(), faces.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cube_is_closed_and_looks_outwards() {
        let (points, faces) = cube();
        let mut volume = 0.;
        for f in &faces {
            let [a, b, c] = f.map(|i| points[i as usize].0);
            let normal = points[f[0] as usize].1;
            assert!((b - a).cross(c - a).dot(normal) > 0.);
            volume += a.dot(b.cross(c)) / 6.;
        }
        assert!((volume - 1.).abs() < 1e-5);
    }

    #[test]
    fn far_meshes_are_simpler_and_keep_their_size() {
        // A bumpy sheet of 40 by 40 squares.
        let n = 41;
        let mut points = Vec::new();
        let mut faces = Vec::new();
        for i in 0..n * n {
            let (x, z) = ((i % n) as f32 / 40., (i / n) as f32 / 40.);
            points.push((
                Vec3::new(x, 0.05 * libm::sinf(x * 9.), z),
                Vec3::Y,
                Vec2::ZERO,
            ));
            if i % n < n - 1 && i / n < n - 1 {
                let i = i as u32;
                let n = n as u32;
                faces.extend([[i, i + n, i + 1], [i + 1, i + n, i + n + 1]]);
            }
        }
        let (some, fewer) = simpler(&points, &faces, 9.);
        let (_, few) = simpler(&points, &faces, 4.);
        assert!(few.len() < fewer.len() && fewer.len() * 5 < faces.len());
        let width = some.iter().map(|p| p.0.x).fold(0., f32::max);
        assert!(width > 0.9 && !few.is_empty());
    }
}
