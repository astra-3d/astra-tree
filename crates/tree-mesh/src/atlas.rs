//! Draws parts of a plant into pictures, on the processor, so that the pictures are the same
//! on every computer and can be made without a graphics card.
use crate::Mesh;
use tree_grow::{Vec2, Vec3};

/// Pictures side by side, in rows from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Atlas {
    /// Width and height in pixels.
    pub size: u32,
    /// Red, green and blue in sRGB, and how much of the pixel is covered. What is not covered
    /// has the colour of what is beside it, so that no dark edges appear when it is scaled.
    pub color: Vec<[u8; 4]>,
    /// Normals for the pictures: to the right, up, and towards the viewer, from 0 to 255.
    pub normal: Vec<[u8; 4]>,
}

/// A place in an atlas, as texture coordinates from the lower left to the upper right.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub low: [f32; 2],
    pub high: [f32; 2],
}

/// What to draw: a mesh, and the frame to look at it.
pub struct Shot {
    pub mesh: Mesh,
    /// Right, up, and towards the viewer.
    pub frame: [Vec3; 3],
    pub origin: Vec3,
}
impl Shot {
    fn place(&self, position: [f32; 3]) -> Vec3 {
        let off = Vec3::from(position) - self.origin;
        Vec3::from(self.frame.map(|axis| off.dot(axis)))
    }
    /// The rectangle in the frame that holds everything.
    pub fn frame_of(&self) -> [Vec2; 2] {
        let mut range = [Vec2::INFINITY, Vec2::NEG_INFINITY];
        for v in &self.mesh.vertices {
            let at = self.place(v.position).truncate();
            range = [range[0].min(at), range[1].max(at)];
        }
        if range[0].x > range[1].x {
            return [Vec2::ZERO, Vec2::ONE];
        }
        // Never without an area.
        [range[0], range[1].max(range[0] + Vec2::splat(1e-5))]
    }
}

/// Samples along each edge of a pixel.
const SAMPLES: usize = 2;
/// Pixels that stay free around a picture, for smaller versions of the texture.
const MARGIN: usize = 4;
/// Pictures that are drawn at the same time. Each needs memory for all its samples.
const AT_ONCE: usize = 4;

/// How much of the relief of leaves is in their pictures.
const VEINS: f32 = 1.2;

/// Colour and normal, or nothing.
type Pixel = Option<([u8; 4], [u8; 4])>;

/// Draws all shots into one square texture.
pub fn draw(shots: &[Shot], size: usize) -> (Atlas, Vec<Cell>) {
    let shapes: Vec<f32> = (shots.iter())
        .map(|s| {
            let [low, high] = s.frame_of();
            (high.x - low.x) / (high.y - low.y)
        })
        .collect();
    let places = layout(&shapes, size);
    let mut atlas = Atlas {
        size: size as u32,
        color: vec![[0; 4]; size * size],
        normal: vec![[128, 128, 255, 255]; size * size],
    };
    let mut cells = Vec::with_capacity(shots.len());
    // Pictures do not depend on each other, so the result is the same as one by one.
    let mut pictures = Vec::with_capacity(shots.len());
    for (some, places) in shots.chunks(AT_ONCE).zip(places.chunks(AT_ONCE)) {
        std::thread::scope(|scope| {
            let threads: Vec<_> = (some.iter().zip(places))
                .map(|(shot, (_, area))| {
                    scope.spawn(move || picture(shot, area.map(|v| v - 2 * MARGIN)))
                })
                .collect();
            for thread in threads {
                match thread.join() {
                    Ok(picture) => pictures.push(picture),
                    Err(panic) => std::panic::resume_unwind(panic),
                }
            }
        });
    }
    for (picture, &([x, y], [width, height])) in pictures.iter().zip(&places) {
        let (w, h) = (width - 2 * MARGIN, height - 2 * MARGIN);
        for (row, pixels) in picture.chunks(w).enumerate() {
            let to = (y + MARGIN + row) * size + x + MARGIN;
            for (column, pixel) in pixels.iter().enumerate() {
                if let Some((color, normal)) = pixel {
                    atlas.color[to + column] = *color;
                    atlas.normal[to + column] = *normal;
                }
            }
        }
        spread(&mut atlas, [x, y], [width, height]);
        let s = size as f32;
        cells.push(Cell {
            low: [(x + MARGIN) as f32 / s, 1. - (y + MARGIN + h) as f32 / s],
            high: [(x + MARGIN + w) as f32 / s, 1. - (y + MARGIN) as f32 / s],
        });
    }
    (atlas, cells)
}

/// Where pictures go that are this wide compared to their height: corners and sizes in pixels.
/// Rows have the same height, and pictures in them the width that fits them, or a long stalk
/// would get a square that shows it as wide as long.
fn layout(shapes: &[f32], size: usize) -> Vec<([usize; 2], [usize; 2])> {
    /// What is narrower still gets some pixels.
    const SLENDER: f32 = 1. / 24.;
    let shapes: Vec<f32> = (shapes.iter())
        .map(|s| s.clamp(SLENDER, 1. / SLENDER))
        .collect();
    let mut widest_first: Vec<usize> = (0..shapes.len()).collect();
    widest_first.sort_by(|a, b| shapes[*b].total_cmp(&shapes[*a]).then(a.cmp(b)));
    let split = |count: usize| {
        let mut rows = vec![(0., Vec::new()); count];
        for &i in &widest_first {
            let mut least = 0;
            for r in 1..count {
                if rows[r].0 < rows[least].0 {
                    least = r;
                }
            }
            rows[least].0 += shapes[i];
            rows[least].1.push(i);
        }
        rows
    };
    // As many pixels for each length as the one gets that has the fewest.
    let fine = |rows: &[(f32, Vec<usize>)]| {
        let most = rows.iter().map(|r| r.0).fold(0., f32::max);
        (1. / most).min(1. / rows.len() as f32)
    };
    let mut best = split(1);
    // More rows than for squares help only pictures that are wide.
    for count in 2..=shapes.len().min(size / (4 * MARGIN)) {
        let rows = split(count);
        if fine(&rows) > fine(&best) {
            best = rows;
        }
    }
    let mut out = vec![([0; 2], [size; 2]); shapes.len()];
    let height = size / best.len();
    for (r, (sum, row)) in best.iter().enumerate() {
        // Each has a little for its margin, however narrow it is.
        let least = 3 * MARGIN;
        let free = size.saturating_sub(least * row.len()) as f32;
        let mut x = 0;
        for &i in row {
            let width = least + (free * shapes[i] / sum) as usize;
            out[i] = ([x, r * height], [width, height]);
            x += width;
        }
    }
    out
}

#[derive(Clone, Copy)]
struct Sample {
    depth: f32,
    color: [f32; 3],
    normal: Vec3,
}

fn picture(shot: &Shot, size: [usize; 2]) -> Vec<Pixel> {
    let [low, high] = shot.frame_of();
    let (wide, tall) = (size[0] * SAMPLES, size[1] * SAMPLES);
    let scale = Vec2::new(wide as f32, tall as f32) / (high - low);
    let empty = Sample {
        depth: f32::NEG_INFINITY,
        color: [0.; 3],
        normal: Vec3::ZERO,
    };
    let mut samples = vec![empty; wide * tall];
    let sections = shot.mesh.sections.iter().flat_map(|s| {
        let photo = s.texture.as_deref().filter(|t| t.leaf);
        let triangles = shot.mesh.indices[s.range()].as_chunks::<3>().0;
        triangles.iter().map(move |t| (t, photo))
    });
    for (t, photo) in sections {
        let corners = [t[0], t[1], t[2]].map(|i| &shot.mesh.vertices[i as usize]);
        let [a, b, c] = corners.map(|v| {
            let p = shot.place(v.position);
            // Rows run down.
            Vec3::new((p.x - low.x) * scale.x, (high.y - p.y) * scale.y, p.z)
        });
        let area = (b - a).truncate().perp_dot((c - a).truncate());
        if area.abs() < 1e-6 {
            continue;
        }
        let normals = corners.map(|v| {
            let n = Vec3::from(v.normal);
            let n = Vec3::from(shot.frame.map(|axis| n.dot(axis)));
            // Thin things are seen from both sides.
            if n.z < 0. { -n } else { n }
        });
        let colors = corners.map(|v| {
            let light = f32::from(v.color[3]) / 255.;
            [0, 1, 2].map(|i| f32::from(v.color[i]) * light)
        });
        // Of the photo of a leaf, the size that has about as many pixels.
        let photo = photo.map(|t| {
            let [a, b, c] = corners.map(|v| Vec2::from(v.uv) * t.side() as f32);
            let mut ratio = ((b - a).perp_dot(c - a) / area).abs();
            let (mut level, mut side) = (0, t.side());
            while ratio > 3. && level + 1 < t.pixels().len() {
                (ratio, level, side) = (ratio / 4., level + 1, side / 2);
            }
            // Colours are multiplied as they are stored, which is near enough to light.
            let bright = libm::powf(t.level, -1. / 2.2) / 255.;
            // The way its picture lies in this one, for its veins.
            let (e, f) = (b - a, c - a);
            let [p, q] =
                [corners[1], corners[2]].map(|v| Vec2::from(v.uv) - Vec2::from(corners[0].uv));
            let turn = p.perp_dot(q);
            let turn = if turn.abs() < 1e-12 { 1e-12 } else { turn };
            let flat = |v: Vec2| Vec3::new(v.x, -v.y, 0.).normalize_or_zero();
            let right = flat((e * q.y - f * p.y) / turn);
            let up = flat((f * p.x - e * q.x) / turn);
            (
                &t.pixels()[level],
                side,
                bright,
                (t.bumps(), t.side(), right, up),
            )
        });
        let from = a.min(b).min(c);
        let to = a.max(b).max(c);
        for y in from.y as usize..(to.y.ceil() as usize).min(tall) {
            for x in from.x as usize..(to.x.ceil() as usize).min(wide) {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let part = |a: Vec3, b: Vec3| {
                    (b.truncate() - a.truncate()).perp_dot(p - a.truncate()) / area
                };
                let share = [part(b, c), part(c, a), part(a, b)];
                if share.iter().any(|s| *s < 0.) {
                    continue;
                }
                let depth = a.z * share[0] + b.z * share[1] + c.z * share[2];
                let sample = &mut samples[y * wide + x];
                if depth <= sample.depth {
                    continue;
                }
                let sum = |v: [f32; 3]| v[0] * share[0] + v[1] * share[1] + v[2] * share[2];
                let mut color = [0, 1, 2].map(|i| sum(colors.map(|c| c[i])));
                let mut normal =
                    normals[0] * share[0] + normals[1] * share[1] + normals[2] * share[2];
                if let Some((pixels, side, bright, (bumps, whole, right, up))) = photo {
                    let [u, v] = [0, 1].map(|i| sum(corners.map(|c| c.uv[i])));
                    let last = side - 1;
                    let x = ((u * side as f32) as usize).min(last);
                    let y = (((1. - v) * side as f32) as usize).min(last);
                    let pixel = pixels[y * side + x];
                    if pixel[3] < 100 {
                        continue;
                    }
                    for (c, p) in color.iter_mut().zip(pixel) {
                        *c = (*c * f32::from(p) * bright).min(255.);
                    }
                    let at = |v: f32| ((v * whole as f32) as usize).min(whole - 1);
                    let bump = bumps[at(1. - v) * whole + at(u)];
                    let [x, y] = [bump[0], bump[1]].map(|b| f32::from(b) / 127.5 - 1.);
                    // Leaves that stand on their edge would be black specks from most sides.
                    normal = normal.normalize_or(Vec3::Z) + Vec3::Z * 0.6;
                    normal = normal.normalize_or(Vec3::Z) + (right * x + up * y) * VEINS;
                }
                *sample = Sample {
                    depth,
                    color,
                    normal: normal.normalize_or(Vec3::Z),
                };
            }
        }
    }
    let mut out = Vec::with_capacity(size[0] * size[1]);
    for y in 0..size[1] {
        for x in 0..size[0] {
            let (mut color, mut normal, mut hits) = ([0_f32; 3], Vec3::ZERO, 0);
            for j in 0..SAMPLES {
                for i in 0..SAMPLES {
                    let s = &samples[(y * SAMPLES + j) * wide + x * SAMPLES + i];
                    if s.depth > f32::NEG_INFINITY {
                        hits += 1;
                        normal += s.normal;
                        (0..3).for_each(|i| color[i] += s.color[i]);
                    }
                }
            }
            if hits == 0 {
                out.push(None);
                continue;
            }
            let [r, g, b] = color.map(|c| (c / hits as f32) as u8);
            let color = [r, g, b, (hits * 255 / (SAMPLES * SAMPLES)) as u8];
            let n = normal.normalize_or(Vec3::Z) * 127.5 + Vec3::splat(127.5);
            out.push(Some((color, [n.x as u8, n.y as u8, n.z as u8, 255])));
        }
    }
    out
}

/// Fills what a picture leaves empty with the colours beside it, and what is far from
/// everything with the average.
fn spread(atlas: &mut Atlas, at: [usize; 2], size: [usize; 2]) {
    const PASSES: usize = 6;
    let wide = atlas.size as usize;
    let (mut sum, mut count) = ([0_u64; 3], 0);
    let mut open = Vec::new();
    for y in at[1]..at[1] + size[1] {
        for x in at[0]..at[0] + size[0] {
            let c = atlas.color[y * wide + x];
            if c[3] > 0 {
                (0..3).for_each(|i| sum[i] += u64::from(c[i]));
                count += 1;
            } else {
                open.push((x, y));
            }
        }
    }
    let mean = sum.map(|s| (s / count.max(1)) as u8);
    let mut filled = vec![false; wide * wide];
    for _ in 0..PASSES {
        let mut found = Vec::new();
        open.retain(|&(x, y)| {
            let (mut color, mut normal, mut near) = ([0_u32; 3], [0_u32; 3], 0);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                let inside = nx >= at[0] as i32
                    && ny >= at[1] as i32
                    && nx < (at[0] + size[0]) as i32
                    && ny < (at[1] + size[1]) as i32;
                if !inside {
                    continue;
                }
                let i = ny as usize * wide + nx as usize;
                if atlas.color[i][3] > 0 || filled[i] {
                    near += 1;
                    (0..3).for_each(|c| {
                        color[c] += u32::from(atlas.color[i][c]);
                        normal[c] += u32::from(atlas.normal[i][c]);
                    });
                }
            }
            if near > 0 {
                let mean = |v: [u32; 3]| v.map(|v| (v / near) as u8);
                found.push((y * wide + x, mean(color), mean(normal)));
            }
            near == 0
        });
        for (i, [r, g, b], [x, y, z]) in found {
            atlas.color[i] = [r, g, b, 0];
            atlas.normal[i] = [x, y, z, 255];
            filled[i] = true;
        }
    }
    for (x, y) in open {
        atlas.color[y * wide + x] = [mean[0], mean[1], mean[2], 0];
    }
}
