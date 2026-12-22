//! Rounded masses with an uneven surface.
use crate::paint::Paint;
use crate::{Mesh, Quality, Vertex};
use std::collections::HashMap;
use std::f32::consts::TAU;
use tree_grow::chance::{child, salt, signed};
use tree_grow::{Blob, Part, Vec3};
use tree_model::Generator;

/// The surface of a form that fits a cube with edges of 1, and its triangles.
type Form = (Vec<Vec3>, Vec<[u32; 3]>);

/// A ball of triangles that are nearly equal: a twenty-sided die whose edges are halved.
fn ball(rounds: usize) -> Form {
    let g = f32::midpoint(1., 5_f32.sqrt());
    let mut points: Vec<Vec3> = [
        (-1., g, 0.),
        (1., g, 0.),
        (-1., -g, 0.),
        (1., -g, 0.),
        (0., -1., g),
        (0., 1., g),
        (0., -1., -g),
        (0., 1., -g),
        (g, 0., -1.),
        (g, 0., 1.),
        (-g, 0., -1.),
        (-g, 0., 1.),
    ]
    .map(|(x, y, z)| Vec3::new(x, y, z).normalize() * 0.5)
    .to_vec();
    let mut faces: Vec<[u32; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..rounds {
        let mut halves = HashMap::new();
        let mut half = |a: u32, b: u32| {
            *halves.entry((a.min(b), a.max(b))).or_insert_with(|| {
                let middle = points[a as usize] + points[b as usize];
                points.push(middle.normalize() * 0.5);
                points.len() as u32 - 1
            })
        };
        faces = (faces.into_iter())
            .flat_map(|[a, b, c]| {
                let (ab, bc, ca) = (half(a, b), half(b, c), half(c, a));
                [[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]
            })
            .collect();
    }
    (points, faces)
}

/// A line of radius and height that is turned around the height.
fn lathe(line: &[(f32, f32)], sides: usize) -> Form {
    let mut points = Vec::new();
    let mut faces = Vec::new();
    let mut before: Option<Vec<u32>> = None;
    for &(r, z) in line {
        let first = points.len() as u32;
        let ring: Vec<u32> = if r == 0. {
            points.push(Vec3::new(0., 0., z));
            vec![first; sides]
        } else {
            for i in 0..sides {
                let (sin, cos) = libm::sincosf(i as f32 / sides as f32 * TAU);
                points.push(Vec3::new(cos * r, sin * r, z));
            }
            (first..first + sides as u32).collect()
        };
        if let Some(below) = &before {
            for i in 0..sides {
                let j = (i + 1) % sides;
                for [a, b, c] in [[below[i], below[j], ring[j]], [below[i], ring[j], ring[i]]] {
                    if a != b && b != c && c != a {
                        faces.push([a, b, c]);
                    }
                }
            }
        }
        before = Some(ring);
    }
    (points, faces)
}

fn form(name: &str, rounds: usize) -> Form {
    let sides = 5 + 3 * rounds;
    let rings = 1 + 2 * rounds;
    let line = |radius: &dyn Fn(f32) -> f32| {
        let mut line = vec![(0., -0.5)];
        line.extend((0..rings).map(|i| {
            let h = i as f32 / rings as f32;
            (radius(h), h - 0.5)
        }));
        line.push((0., 0.5));
        line
    };
    match name {
        "cone" => lathe(&line(&|h| 0.5 * (1. - h)), sides),
        "dome" => lathe(&line(&|h| 0.5 * (1. - h * h).sqrt()), sides),
        "drop" => {
            // It starts in a point, so the first ring is a little higher.
            let radius = |h: f32| 1.3 * h.sqrt() * (1. - h);
            let low = 0.35 / rings as f32;
            lathe(&line(&|h| radius(h.max(low))), sides)
        }
        _ => ball(rounds),
    }
}

/// Smooth random numbers from -1 to 1 in space.
fn noise(key: u64, at: Vec3) -> f32 {
    let cell = at.floor();
    let t = at - cell;
    let t = t * t * (Vec3::splat(3.) - 2. * t);
    let corner = |x: f32, y: f32, z: f32| {
        let part = |v: f32| (v as i64 as u64) & 0xFFFF;
        let c = cell + Vec3::new(x, y, z);
        signed(key, part(c.x) | part(c.y) << 16 | part(c.z) << 32)
    };
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let plane = |z: f32| {
        mix(
            mix(corner(0., 0., z), corner(1., 0., z), t.x),
            mix(corner(0., 1., z), corner(1., 1., z), t.x),
            t.y,
        )
    };
    mix(plane(0.), plane(1.), t.z)
}

/// What blobs of a generator are made of.
pub struct BlobMaker {
    form: Form,
    lumps: f32,
    pitch: f32,
    flutter: f32,
}
impl BlobMaker {
    pub fn new(g: &Generator, quality: Quality) -> Self {
        let rounds = (g.number("rounds") as i32 + quality.rounds()).max(0) as usize;
        Self {
            form: form(g.choice("form"), rounds),
            lumps: g.number("lumps"),
            pitch: 2. / g.number("lump_size"),
            flutter: g.number("flutter"),
        }
    }

    pub fn add(&self, out: &mut Mesh, paint: &Paint, part: &Part, blob: &Blob) {
        let (points, faces) = &self.form;
        let key = child(part.key, salt("lumps"));
        let color = paint.tint(part.key);
        let places: Vec<Vec3> = points
            .iter()
            .map(|p| {
                let swell = 1. + self.lumps * noise(key, *p * self.pitch * 2. + Vec3::splat(64.));
                blob.position + blob.rotation * (*p * swell * blob.size)
            })
            .collect();
        let mut normals = vec![Vec3::ZERO; places.len()];
        let first = out.vertices.len() as u32;
        for f in faces {
            let [a, b, c] = f.map(|i| places[i as usize]);
            let face = (b - a).cross(c - a);
            f.iter().for_each(|&i| normals[i as usize] += face);
            out.indices.extend(f.map(|i| first + i));
        }
        for ((p, place), normal) in points.iter().zip(&places).zip(normals) {
            let away = *place - blob.position;
            let normal = normal.normalize_or(away.normalize_or(Vec3::Y));
            out.vertices.push(Vertex {
                position: place.to_array(),
                normal: normal.to_array(),
                uv: [p.x + 0.5, p.z + 0.5],
                color,
                wind: [
                    0.,
                    blob.swing,
                    self.flutter * blob.size.z * (p.z + 0.5),
                    part.phase,
                ],
            });
        }
    }
}
