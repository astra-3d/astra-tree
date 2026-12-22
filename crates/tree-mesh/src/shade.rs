//! What corners learn from the plant as a whole.
use crate::{Mesh, Surface, Vertex};
use tree_grow::Vec3;

/// Cells along each edge of the box around a plant.
const CELLS: usize = 20;

/// Darkens what lies behind much foliage, seen from the sky. The box around the plant is
/// divided into cells, and light gets weaker by what each of them holds.
pub fn ambient(mesh: &mut Mesh, strength: f32) {
    let low = Vec3::from(mesh.bounds[0]);
    let size = Vec3::from(mesh.bounds[1]) - low;
    if strength <= 0. || size.min_element() <= 0. {
        return;
    }
    let cell = size / CELLS as f32;
    let index = |x: usize, y: usize, z: usize| (y * CELLS + z) * CELLS + x;
    let mut leaves = vec![0_f32; CELLS * CELLS * CELLS];
    for section in mesh.sections.iter().filter(|s| s.surface.is_thin()) {
        // Cards are partly empty.
        let filled = if section.surface == Surface::Card {
            0.5
        } else {
            1.
        };
        for t in mesh.indices[section.range()].as_chunks::<3>().0 {
            let [a, b, c] =
                [t[0], t[1], t[2]].map(|i| Vec3::from(mesh.vertices[i as usize].position));
            let at = ((a + b + c) / 3. - low) / cell;
            let [x, y, z] = at.to_array().map(|v| (v as usize).min(CELLS - 1));
            leaves[index(x, y, z)] += (b - a).cross(c - a).length() * 0.5 * filled;
        }
    }
    // Leaves hang in all directions, so half of their area is in the way.
    let wall = 0.5 / (cell.x * cell.y * cell.z).powf(2. / 3.);
    leaves.iter_mut().for_each(|a| *a *= wall);
    const WAYS: [(i32, i32, i32); 9] = [
        (0, 1, 0),
        (1, 1, 0),
        (-1, 1, 0),
        (0, 1, 1),
        (0, 1, -1),
        (1, 0, 1),
        (-1, 0, 1),
        (1, 0, -1),
        (-1, 0, -1),
    ];
    let mut light = vec![0_f32; leaves.len()];
    for y in 0..CELLS {
        for z in 0..CELLS {
            for x in 0..CELLS {
                let mut sum = 0.;
                for (dx, dy, dz) in WAYS {
                    // Half of its own cell lies before it.
                    let mut depth = leaves[index(x, y, z)] * 0.5;
                    let mut at = [x as i32 + dx, y as i32 + dy, z as i32 + dz];
                    while at.iter().all(|v| (0..CELLS as i32).contains(v)) && depth < 6. {
                        depth += leaves[index(at[0] as usize, at[1] as usize, at[2] as usize)];
                        at = [at[0] + dx, at[1] + dy, at[2] + dz];
                    }
                    sum += libm::expf(-depth * 0.6);
                }
                light[index(x, y, z)] = sum / WAYS.len() as f32;
            }
        }
    }
    for v in &mut mesh.vertices {
        // Between the middles of eight cells.
        let at = ((Vec3::from(v.position) - low) / cell - Vec3::splat(0.5))
            .clamp(Vec3::ZERO, Vec3::splat(CELLS as f32 - 1.001));
        let [x, y, z] = at.to_array().map(|v| v as usize);
        let t = at - at.floor();
        let mut here = 0.;
        for i in 0..8 {
            let (i, j, k) = (i & 1, i >> 1 & 1, i >> 2);
            let part = |on: usize, t: f32| if on == 1 { t } else { 1. - t };
            here += light[index(x + i, y + j, z + k)] * part(i, t.x) * part(j, t.y) * part(k, t.z);
        }
        v.color[3] = (255. * (1. - strength * (1. - here))) as u8;
    }
}

/// Turns the triangles of thin things so that they face the way of their normals. They are
/// seen from both sides, but programs turn the normals around on the back.
pub fn face(mesh: &mut Mesh) {
    for section in mesh.sections.iter().filter(|s| s.surface.is_thin()) {
        for t in mesh.indices[section.range()].as_chunks_mut::<3>().0 {
            let corners = t.map(|i| &mesh.vertices[i as usize]);
            // Cards that turn to the viewer face it already.
            if corners[0].turn != [0.; 2] {
                continue;
            }
            let [a, b, c] = corners.map(|v| Vec3::from(v.position));
            let normal: Vec3 = corners.iter().map(|v| Vec3::from(v.normal)).sum();
            if (b - a).cross(c - a).dot(normal) < 0. {
                t.swap(1, 2);
            }
        }
    }
}

/// Turns the normals of a section away from the middle of the foliage.
pub fn soften(mesh: &mut Mesh, middle: Vec3, section: usize, share: f32) {
    if share <= 0. {
        return;
    }
    let range = mesh.sections[section].range();
    let Some(&first) = mesh.indices[range.clone()].iter().min() else {
        return;
    };
    let last = mesh.indices[range].iter().max().copied().unwrap_or(first);
    for v in &mut mesh.vertices[first as usize..=last as usize] {
        let normal = Vec3::from(v.normal);
        let away = (Vec3::from(v.position) - middle).normalize_or(normal);
        v.normal = normal.lerp(away, share).normalize_or(away).to_array();
    }
}

/// Gives every triangle a flat face, for which it needs corners of its own.
pub fn facet(mesh: &mut Mesh) {
    let mut vertices = Vec::with_capacity(mesh.indices.len());
    let cards = |at: usize| {
        (mesh.sections.iter()).any(|s| s.surface == Surface::Card && s.range().contains(&at))
    };
    for (i, t) in mesh.indices.as_chunks::<3>().0.iter().enumerate() {
        let corners = [t[0], t[1], t[2]].map(|i| mesh.vertices[i as usize]);
        let [a, b, c] = corners.map(|v| Vec3::from(v.position));
        let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
        // On the side where it was.
        let was: Vec3 = corners.iter().map(|v| Vec3::from(v.normal)).sum();
        let normal = if normal.dot(was) < 0. {
            -normal
        } else {
            normal
        };
        let normal = normal.to_array();
        if cards(i * 3) {
            vertices.extend(corners);
        } else {
            vertices.extend(corners.map(|v| Vertex { normal, ..v }));
        }
    }
    mesh.vertices = vertices;
    mesh.indices = (0..mesh.indices.len() as u32).collect();
}

/// How far everything moves when the whole plant bends: nothing at the ground, `sway` times
/// the height at the top.
pub fn sway(mesh: &mut Mesh, sway: f32) {
    let height = mesh.bounds[1][1].max(1e-6);
    for v in &mut mesh.vertices {
        let h = (v.position[1] / height).max(0.);
        v.wind[0] = sway * height * h * h;
    }
}
