//! Holes in bark, with walls behind them.
use crate::noise::noise;
use crate::{Mesh, Vertex};
use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;
use tree_grow::Vec3;

/// The walls behind an opening.
pub struct Cave {
    pub key: u64,
    /// The way in, as long as it is deep.
    pub inward: Vec3,
    pub rings: usize,
    pub uneven: f32,
}
impl Cave {
    /// How far in the ring at a share of the way to the end is, and how wide it is there.
    pub fn profile(t: f32) -> (f32, f32) {
        let (sin, cos) = libm::sincosf(t * FRAC_PI_2);
        (sin, libm::powf(cos.max(0.), 0.55))
    }
    /// Rings from the opening, which is not one of them, to the last one before the end, and the
    /// end itself. `change` finishes a corner, given its share of the way.
    pub fn rings(
        &self,
        opening: &[Vertex],
        change: impl Fn(Vertex, f32) -> Vertex,
    ) -> (Vec<Vec<Vertex>>, Vertex) {
        let place = |v: &Vertex| Vec3::from(v.position);
        let middle = opening.iter().map(place).sum::<Vec3>() / opening.len() as f32;
        let wide = opening.iter().map(|v| place(v).distance(middle));
        let wide = wide.fold(0., f32::max).max(1e-6);
        let rings = (1..self.rings.max(1)).map(|i| {
            let t = i as f32 / self.rings as f32;
            let (deep, share) = Self::profile(t);
            let ring = opening.iter().map(|v| {
                let off = place(v) - middle;
                let at = (off * share + self.inward * deep) / wide * 1.7 + Vec3::splat(64.);
                let share = share * (1. + self.uneven * noise(self.key, at)).min(1.05);
                let position = (middle + self.inward * deep + off * share).to_array();
                change(Vertex { position, ..*v }, t)
            });
            ring.collect()
        });
        let end = Vertex {
            position: (middle + self.inward).to_array(),
            ..opening[0]
        };
        (rings.collect(), change(end, 1.))
    }
}

/// Joins rings of corners, which run counter-clockwise seen from outside and go inwards, and
/// closes the last one with a single corner. All get smooth normals.
pub fn wall(out: &mut Mesh, rings: &[Vec<Vertex>], end: Vertex) {
    let first = out.vertices.len() as u32;
    let start = out.indices.len();
    let count = rings[0].len() as u32;
    out.vertices.extend(rings.iter().flatten().copied());
    out.vertices.push(end);
    for i in 0..count {
        let next = (i + 1) % count;
        for r in 0..rings.len() as u32 - 1 {
            let (a, b) = (first + r * count + i, first + r * count + next);
            let (c, d) = (a + count, b + count);
            out.indices.extend([a, b, d, a, d, c]);
        }
        let last = first + (rings.len() as u32 - 1) * count;
        let end = first + rings.len() as u32 * count;
        out.indices.extend([last + i, last + next, end]);
    }
    smooth(out, first, start);
}

/// Gives corners from `first` on the normals of the triangles from `start` on.
pub fn smooth(out: &mut Mesh, first: u32, start: usize) {
    let mut normals = vec![Vec3::ZERO; out.vertices.len() - first as usize];
    for t in out.indices[start..].as_chunks::<3>().0 {
        let face = face(out, t);
        for i in t.iter().filter(|i| **i >= first) {
            normals[(i - first) as usize] += face;
        }
    }
    for (v, n) in out.vertices[first as usize..].iter_mut().zip(normals) {
        v.normal = n.normalize_or(Vec3::from(v.normal)).to_array();
    }
}
fn face(mesh: &Mesh, t: &[u32; 3]) -> Vec3 {
    let [a, b, c] = t.map(|i| Vec3::from(mesh.vertices[i as usize].position));
    (b - a).cross(c - a)
}

/// Gives corners at the same place the same normal, for all places of these that are given.
pub fn weld(mesh: &mut Mesh, places: &[Vertex]) {
    let name = |v: &Vertex| v.position.map(f32::to_bits);
    let mut sums: BTreeMap<[u32; 3], Vec3> = places.iter().map(|v| (name(v), Vec3::ZERO)).collect();
    let all = |f: fn(Vec3, Vec3) -> Vec3| places.iter().map(|v| Vec3::from(v.position)).reduce(f);
    let (Some(low), Some(high)) = (all(Vec3::min), all(Vec3::max)) else {
        return;
    };
    let near = |v: &Vertex| {
        let p = Vec3::from(v.position);
        p.clamp(low, high) == p
    };
    for t in mesh.indices.as_chunks::<3>().0 {
        for i in t {
            let v = &mesh.vertices[*i as usize];
            if near(v)
                && let Some(sum) = sums.get_mut(&name(v))
            {
                *sum += face(mesh, t);
            }
        }
    }
    for v in mesh.vertices.iter_mut().filter(|v| near(v)) {
        if let Some(sum) = sums.get(&name(v)) {
            v.normal = sum.normalize_or(Vec3::from(v.normal)).to_array();
        }
    }
}

/// Cuts a hole into all triangles from `start` on that face the same way as `out`. Its outline
/// is convex and runs counter-clockwise seen from outside.
pub fn cut(mesh: &mut Mesh, start: usize, outline: &[Vec3], out: Vec3) {
    let old = mesh.indices.split_off(start);
    let count = outline.len();
    // Planes through the edges. In front of one is outside of the hole.
    let planes: Vec<(Vec3, Vec3)> = (0..count)
        .map(|i| {
            (
                outline[i],
                (outline[(i + 1) % count] - outline[i]).cross(out),
            )
        })
        .collect();
    let reach = outline.iter().map(|p| p.distance(outline[0]));
    let reach = reach.fold(0., f32::max);
    for t in old.as_chunks::<3>().0 {
        let faces = face(mesh, t).dot(out) > 0.;
        let mut inside: Vec<Vertex> = t.map(|i| mesh.vertices[i as usize]).to_vec();
        // The other side of a bent branch may face this way too.
        let high = |v: &Vertex| (Vec3::from(v.position) - outline[0]).dot(out);
        let close = inside.iter().any(|v| high(v) > -reach);
        let mut kept = Vec::new();
        for (on, way) in &planes {
            if !faces || !close || inside.is_empty() {
                break;
            }
            let far = |v: &Vertex| (Vec3::from(v.position) - *on).dot(*way);
            let (mut within, mut without) = (Vec::new(), Vec::new());
            for (i, a) in inside.iter().enumerate() {
                let b = &inside[(i + 1) % inside.len()];
                let (d, e) = (far(a), far(b));
                if d <= 0. {
                    within.push(*a);
                }
                if d >= 0. {
                    without.push(*a);
                }
                if d * e < 0. {
                    let v = between(a, b, d / (d - e));
                    within.push(v);
                    without.push(v);
                }
            }
            // Corners on the plane alone are no piece.
            if without.iter().any(|v| far(v) > 1e-7 * reach) && without.len() > 2 {
                kept.push(without);
            }
            inside = if within.iter().any(|v| far(v) < -1e-7 * reach) && within.len() > 2 {
                within
            } else {
                Vec::new()
            };
        }
        if !faces || !close || inside.is_empty() {
            mesh.indices.extend(t);
            continue;
        }
        for piece in kept {
            let first = mesh.vertices.len() as u32;
            for i in 2..piece.len() as u32 {
                mesh.indices.extend([first, first + i - 1, first + i]);
            }
            mesh.vertices.extend(piece);
        }
    }
}
fn between(a: &Vertex, b: &Vertex, t: f32) -> Vertex {
    fn mix<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
    }
    Vertex {
        position: mix(a.position, b.position, t),
        normal: Vec3::from(mix(a.normal, b.normal, t))
            .normalize_or(Vec3::from(a.normal))
            .to_array(),
        uv: mix(a.uv, b.uv, t),
        color: mix(a.color.map(f32::from), b.color.map(f32::from), t).map(|c| (c + 0.5) as u8),
        turn: mix(a.turn, b.turn, t),
        wind: mix(a.wind, b.wind, t),
    }
}
