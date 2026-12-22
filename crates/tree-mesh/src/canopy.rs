//! Canopies: one closed skin around a branch and all that grows on it, for chunky crowns.
//!
//! Every stretch of wood fills the space around it up to a distance, and puffs move that
//! limit in and out. A grid of cells finds where it is, with one corner in every cell that it
//! crosses.
use crate::paint::Paint;
use crate::{Mesh, Quality, Vertex};
use std::f32::consts::TAU;
use tree_grow::chance::{child, salt, share, signed};
use tree_grow::{Canopy, Part, Plant, Shape, Vec3};
use tree_model::{Generator, Kind};

/// Cells along an edge of the grid. Larger canopies get larger cells.
const MOST: f32 = 96.;
/// Far away from any wood.
const FAR: f32 = 1e6;

/// What canopies of a generator are made of.
pub struct CanopyMaker {
    /// Whether what grows on the branch is inside too.
    all: bool,
    taper: f32,
    flat: f32,
    plate: f32,
    lumps: f32,
    /// Sizes compared to the thickness.
    lump_size: f32,
    facet: f32,
    facing: f32,
    flutter: f32,
    below: Paint,
    /// The branches on every part, once they are known.
    twigs: Option<Vec<Vec<u32>>>,
}

/// How thick a canopy is at a place from 0 where it starts to 1 where it ends.
fn swell(taper: f32, place: f32) -> f32 {
    if taper > 0. {
        1. - taper * place
    } else {
        1. + taper * (1. - place)
    }
}

/// Turns a place around the vertical.
type Turn<'a> = &'a dyn Fn(Vec3) -> Vec3;

/// A stretch of wood: its ends, and how far the canopy reaches from them.
struct Stretch {
    ends: [Vec3; 2],
    reach: [f32; 2],
}

impl CanopyMaker {
    pub fn new(g: &Generator, quality: Quality) -> Self {
        let coarse = match quality {
            Quality::Billboard | Quality::Low => 1.8,
            Quality::Medium => 1.35,
            Quality::High => 1.,
            Quality::Cinematic => 0.6,
        };
        Self {
            all: g.choice("wraps") == "all",
            taper: g.number("taper"),
            flat: g.number("flat"),
            plate: g.number("plate"),
            lumps: g.number("lumps"),
            lump_size: g.number("lump_size"),
            // Cells that are larger than the canopy is thick would lose parts of it.
            facet: (g.number("facet") * coarse).min(1.1),
            facing: g.number("facing"),
            flutter: g.number("flutter"),
            below: Paint::of(g, "under"),
            twigs: None,
        }
    }

    /// The wood inside a canopy, turned by `turn` around the vertical.
    fn wood(
        &mut self,
        (generators, plant): (&[Generator], &Plant),
        (host, canopy): (u32, &Canopy),
        turn: impl Fn(Vec3) -> Vec3,
    ) -> Vec<Stretch> {
        let [start, end] = canopy.range;
        let taper = self.taper;
        let along = |place: f32| (place - start) / (end - start).max(1e-6);
        let mut out = Vec::new();
        // Shorter stretches than this make no difference, and what is thinner than a cell would
        // fall through the grid.
        let cell = canopy.size * self.facet;
        let least = cell * 0.5;
        let mut add = |at: u32, range: [f32; 2], thick: &dyn Fn(f32) -> f32| {
            let part = &plant.parts[at as usize];
            let Shape::Branch(branch) = part.shape else {
                return;
            };
            let length = branch.length * (range[1] - range[0]);
            let steps = (length / least).ceil().clamp(1., branch.count as f32) as usize;
            let points = (0..=steps).filter_map(|i| {
                let place = range[0] + (range[1] - range[0]) * i as f32 / steps as f32;
                let point = plant.sample(part, place)?;
                Some((
                    turn(point.position),
                    (canopy.size * thick(place)).max(cell * 0.9) + point.radius,
                ))
            });
            let points: Vec<_> = points.collect();
            out.extend(points.windows(2).map(|w| Stretch {
                ends: [w[0].0, w[1].0],
                reach: [w[0].1, w[1].1],
            }));
        };
        add(host, [start, end], &|place| swell(taper, along(place)));
        if !self.all {
            return out;
        }
        let twigs = self.twigs.get_or_insert_with(|| {
            let mut twigs = vec![Vec::new(); plant.parts.len()];
            for (i, part) in plant.parts.iter().enumerate() {
                if let Some(on) = part.parent
                    && generators[part.generator as usize].kind == Kind::Branch
                {
                    twigs[on as usize].push(i as u32);
                }
            }
            twigs
        });
        let inside = |t: &&u32| (start..=end).contains(&plant.parts[**t as usize].place);
        // Everything further out is as thick as the canopy is where its bough begins.
        let mut open: Vec<(u32, f32)> = (twigs[host as usize].iter().filter(inside))
            .map(|&t| (t, along(plant.parts[t as usize].place)))
            .collect();
        while let Some((at, place)) = open.pop() {
            let swell = swell(taper, place);
            add(at, [0., 1.], &|_| swell);
            open.extend(twigs[at as usize].iter().map(|&t| (t, place)));
        }
        out
    }

    pub fn add(
        &mut self,
        out: &mut Mesh,
        (generators, plant): (&[Generator], &Plant),
        paint: &Paint,
        (part, canopy): (&Part, &Canopy),
    ) {
        let Some(host) = part.parent else { return };
        // Every canopy has a grid that is turned its own way, so faces do not line up.
        let (sin, cos) = libm::sincosf(TAU * share(part.key, salt("grid")));
        let there = |p: Vec3| Vec3::new(cos * p.x - sin * p.z, p.y, sin * p.x + cos * p.z);
        let back = |p: Vec3| Vec3::new(cos * p.x + sin * p.z, p.y, cos * p.z - sin * p.x);
        let mut wood = self.wood((generators, plant), (host, canopy), there);
        if self.plate > 0. {
            let ends = wood.iter().flat_map(|s| s.ends);
            let top = ends.fold(f32::NEG_INFINITY, |top, end| top.max(end.y));
            for end in wood.iter_mut().flat_map(|s| &mut s.ends) {
                end.y = top - (top - end.y) * (1. - self.plate);
            }
        }
        let Some(first) = wood.first() else { return };
        let more = 1. + self.lumps;
        let (mut low, mut high) = (first.ends[0], first.ends[0]);
        for s in &wood {
            for (end, reach) in s.ends.iter().zip(s.reach) {
                low = low.min(*end - Vec3::splat(reach * more));
                high = high.max(*end + Vec3::splat(reach * more));
            }
        }
        let cell = (canopy.size * self.facet).max((high - low).max_element() / MOST);
        let mut grid = Grid::new(low, high, cell);
        for s in &wood {
            let above = 1. + self.plate;
            grid.fill(s, [above / (1. - 0.9 * self.flat), above], more);
        }
        let puffs = child(part.key, salt("puffs"));
        let pitch = 1. / (canopy.size * self.lump_size);
        grid.change(|at, v, reach| {
            // No puff reaches from here to the edge.
            if v.abs() > self.lumps * reach.min(canopy.size) + 2. * cell {
                return v;
            }
            let puff = 1. - 1.6 * nearest(puffs, at * pitch + Vec3::splat(512.));
            v - self.lumps * reach.min(canopy.size) * puff
        });
        let (places, faces) = grid.skin();
        self.dress(
            out,
            plant,
            paint,
            part,
            (host, canopy),
            (&places, &faces, &back),
        );
    }

    /// Gives corners their colour, wind and normal.
    fn dress(
        &self,
        out: &mut Mesh,
        plant: &Plant,
        paint: &Paint,
        part: &Part,
        (host, canopy): (u32, &Canopy),
        (places, faces, back): (&[Vec3], &[[u32; 3]], Turn<'_>),
    ) {
        let places: Vec<Vec3> = places.iter().map(|p| back(*p)).collect();
        let first = out.vertices.len() as u32;
        let mut normals = vec![Vec3::ZERO; places.len()];
        for f in faces {
            let [a, b, c] = f.map(|i| places[i as usize]);
            let face = (b - a).cross(c - a);
            f.iter().for_each(|&i| normals[i as usize] += face);
            out.indices.extend(f.map(|i| first + i));
        }
        let heights = places.iter().map(|p| p.y);
        let low = heights.clone().fold(f32::INFINITY, f32::min);
        let high = heights.fold(f32::NEG_INFINITY, f32::max);
        let (light, dark) = (paint.tint(part.key), self.below.tint(part.key));
        let spine = plant.spine(&plant.parts[host as usize]);
        for (place, normal) in places.iter().zip(normals) {
            let normal = normal.normalize_or(Vec3::Y);
            let height = (place.y - low) / (high - low).max(1e-6);
            let up = 0.5 + 0.5 * normal.y;
            let t = height + (up - height) * self.facing;
            let t = t * t * (3. - 2. * t);
            let mix = |i: usize| {
                let (from, to) = (f32::from(dark[i]), f32::from(light[i]));
                (from + (to - from) * t).round() as u8
            };
            // It moves with the nearest place on its branch, all of it as one.
            let near = spine.iter().fold((f32::INFINITY, 0.), |best, p| {
                let far = p.position.distance_squared(*place);
                if far < best.0 { (far, p.swing) } else { best }
            });
            out.vertices.push(Vertex {
                position: place.to_array(),
                normal: normal.to_array(),
                uv: [up, height],
                color: [mix(0), mix(1), mix(2), 255],
                turn: [0.; 2],
                wind: [0., near.1, self.flutter * canopy.size * height, part.phase],
            });
        }
    }
}

/// How far the nearest of some scattered points is, from 0 to about 1. There is one in every
/// cube with edges of 1.
fn nearest(key: u64, at: Vec3) -> f32 {
    let cell = at.floor();
    let mut best = f32::INFINITY;
    for i in 0..27 {
        let step = Vec3::new((i % 3) as f32, (i / 3 % 3) as f32, (i / 9) as f32) - Vec3::ONE;
        let cube = cell + step;
        let bits = |v: f32| (v as i64 as u64) & 0xFFFF;
        let here = child(key, bits(cube.x) | bits(cube.y) << 16 | bits(cube.z) << 32);
        let by = |axis| 0.5 + 0.35 * signed(here, axis);
        best = best.min((cube + Vec3::new(by(1), by(2), by(3))).distance_squared(at));
    }
    best.sqrt()
}

/// Numbers on the corners of cubes, below 0 inside of something.
struct Grid {
    low: Vec3,
    cell: f32,
    size: [usize; 3],
    values: Vec<f32>,
    /// How far the nearest wood reaches.
    reach: Vec<f32>,
}
impl Grid {
    /// From `low` to `high` with room around it.
    fn new(low: Vec3, high: Vec3, cell: f32) -> Self {
        let low = low - Vec3::splat(cell * 1.5);
        let size = ((high - low) / cell).to_array();
        let size = size.map(|v| v.ceil() as usize + 3);
        let count = size[0] * size[1] * size[2];
        Self {
            low,
            cell,
            size,
            values: vec![FAR; count],
            reach: vec![0.; count],
        }
    }
    fn index(&self, [x, y, z]: [usize; 3]) -> usize {
        (z * self.size[1] + y) * self.size[0] + x
    }
    fn place(&self, at: [usize; 3]) -> Vec3 {
        self.low + Vec3::from(at.map(|v| v as f32)) * self.cell
    }
    /// Lowers the numbers around a stretch of wood. What is below and above it counts as
    /// `steep` times as far away, which makes it flat there.
    fn fill(&mut self, wood: &Stretch, steep: [f32; 2], more: f32) {
        let [a, b] = wood.ends;
        let reach = wood.reach[0].max(wood.reach[1]) * more + 2. * self.cell;
        let first = (a.min(b) - Vec3::splat(reach) - self.low) / self.cell;
        let last = (a.max(b) + Vec3::splat(reach) - self.low) / self.cell;
        let first = first.to_array().map(|v| v.max(0.) as usize);
        let last = last.to_array().map(|v| v.max(0.) as usize);
        let line = b - a;
        let length = line.length_squared().max(1e-12);
        for z in first[2]..=last[2].min(self.size[2] - 1) {
            for y in first[1]..=last[1].min(self.size[1] - 1) {
                for x in first[0]..=last[0].min(self.size[0] - 1) {
                    let at = self.place([x, y, z]);
                    let t = ((at - a).dot(line) / length).clamp(0., 1.);
                    let mut away = at - (a + line * t);
                    away.y *= steep[usize::from(away.y > 0.)];
                    let reach = wood.reach[0] + (wood.reach[1] - wood.reach[0]) * t;
                    let i = self.index([x, y, z]);
                    let value = away.length() - reach;
                    if value < self.values[i] {
                        self.values[i] = value;
                        self.reach[i] = reach;
                    }
                }
            }
        }
    }
    /// Changes the numbers near something. The outermost ones stay outside.
    fn change(&mut self, by: impl Fn(Vec3, f32, f32) -> f32) {
        for z in 1..self.size[2] - 1 {
            for y in 1..self.size[1] - 1 {
                for x in 1..self.size[0] - 1 {
                    let i = self.index([x, y, z]);
                    if self.values[i] < FAR {
                        self.values[i] = by(self.place([x, y, z]), self.values[i], self.reach[i]);
                    }
                }
            }
        }
        let last = self.size.map(|s| s - 1);
        for i in 0..self.values.len() {
            let at = [
                i % self.size[0],
                i / self.size[0] % self.size[1],
                i / self.size[0] / self.size[1],
            ];
            if (0..3).any(|k| at[k] == 0 || at[k] == last[k]) {
                self.values[i] = self.values[i].max(self.cell);
            }
        }
    }
    /// The surface where the numbers are 0: corners, and triangles that face outwards.
    fn skin(&self) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let step = |mut at: [usize; 3], axis: usize| {
            at[axis] += 1;
            at
        };
        let value = |at| self.values[self.index(at)];
        let mut corners = vec![u32::MAX; self.values.len()];
        let mut places = Vec::new();
        for z in 0..self.size[2] - 1 {
            for y in 0..self.size[1] - 1 {
                for x in 0..self.size[0] - 1 {
                    let (mut sum, mut count) = (Vec3::ZERO, 0.);
                    for axis in 0..3 {
                        for side in 0..4 {
                            let mut a = [x, y, z];
                            a[(axis + 1) % 3] += side & 1;
                            a[(axis + 2) % 3] += side >> 1;
                            let b = step(a, axis);
                            let (from, to) = (value(a), value(b));
                            if (from < 0.) != (to < 0.) {
                                let t = from / (from - to);
                                sum += self.place(a).lerp(self.place(b), t);
                                count += 1.;
                            }
                        }
                    }
                    if count > 0. {
                        corners[self.index([x, y, z])] = places.len() as u32;
                        places.push(sum / count);
                    }
                }
            }
        }
        let mut faces = Vec::new();
        for z in 1..self.size[2] - 1 {
            for y in 1..self.size[1] - 1 {
                for x in 1..self.size[0] - 1 {
                    let at = [x, y, z];
                    for axis in 0..3 {
                        let inside = value(at) < 0.;
                        if inside == (value(step(at, axis)) < 0.) {
                            continue;
                        }
                        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                        let corner = |du: usize, dv: usize| {
                            let mut cube = at;
                            cube[u] -= du;
                            cube[v] -= dv;
                            corners[self.index(cube)]
                        };
                        let mut q = [corner(1, 1), corner(0, 1), corner(0, 0), corner(1, 0)];
                        if !inside {
                            q.reverse();
                        }
                        let far = |a: u32, b: u32| {
                            places[a as usize].distance_squared(places[b as usize])
                        };
                        // Along the shorter diagonal.
                        let [a, b, c, d] = q;
                        if far(a, c) <= far(b, d) {
                            faces.extend([[a, b, c], [a, c, d]]);
                        } else {
                            faces.extend([[a, b, d], [b, c, d]]);
                        }
                    }
                }
            }
        }
        (places, faces)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Mesh, Quality, mesh};
    use std::collections::HashMap;
    use tree_grow::{Limits, Vec3, grow};
    use tree_model::{Generator, Kind, Model};

    /// A trunk with four boughs and a canopy, of which only the canopy is returned.
    fn canopy(quality: Quality, change: impl Fn(&mut Generator)) -> Mesh {
        let mut m = Model::new("");
        let trunk = m.add(Kind::Branch, "", m.root()).unwrap();
        m.generator_mut(trunk).unwrap().set_number("length", 4.);
        let boughs = m.add(Kind::Branch, "", trunk).unwrap();
        m.generator_mut(boughs).unwrap().set_number("count", 4.);
        let id = m.add(Kind::Canopy, "", trunk).unwrap();
        change(m.generator_mut(id).unwrap());
        let mut out = mesh(&m, &grow(&m, Limits::default()), quality);
        let own = out.sections.pop().unwrap();
        assert_eq!(own.generator, 3);
        out.indices = out.indices[own.range()].to_vec();
        out
    }
    /// The highest point of the trunk in there.
    fn trunk_top() -> f32 {
        let mut m = Model::new("");
        let trunk = m.add(Kind::Branch, "", m.root()).unwrap();
        m.generator_mut(trunk).unwrap().set_number("length", 4.);
        mesh(&m, &grow(&m, Limits::default()), Quality::High).bounds[1][1]
    }
    fn corners(m: &Mesh) -> impl Iterator<Item = [Vec3; 3]> {
        let at = |i: u32| Vec3::from(m.vertices[i as usize].position);
        let faces = m.indices.as_chunks::<3>().0.iter();
        faces.map(move |t| t.map(at))
    }

    #[test]
    fn a_canopy_is_closed_and_faces_outwards() {
        for quality in [Quality::Low, Quality::High, Quality::Cinematic] {
            for lumps in [0., 1.] {
                let m = canopy(quality, |g| g.set_number("lumps", lumps));
                let mut edges: HashMap<_, i32> = HashMap::new();
                for t in m.indices.as_chunks::<3>().0 {
                    for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        *edges.entry((a.min(b), a.max(b))).or_default() +=
                            if a < b { 1 } else { -1 };
                    }
                }
                assert!(!edges.is_empty() && edges.values().all(|n| *n == 0));
                let volume: f32 = corners(&m).map(|[a, b, c]| a.dot(b.cross(c)) / 6.).sum();
                assert!(volume > 0.5, "{quality:?}: {volume}");
            }
        }
    }

    #[test]
    fn settings_do_what_they_say() {
        let size = |m: &Mesh| {
            let all = || corners(m).flatten();
            let low = all().fold(Vec3::INFINITY, Vec3::min);
            (low, all().fold(Vec3::NEG_INFINITY, Vec3::max))
        };
        let smooth = |g: &mut Generator| g.set_number("lumps", 0.);
        let (low, high) = size(&canopy(Quality::High, smooth));
        let (flat, same) = size(&canopy(Quality::High, |g| {
            smooth(g);
            g.set_number("flat", 1.);
        }));
        assert!(flat.y > low.y + 0.2, "{} {}", flat.y, low.y);
        assert!((same.y - high.y).abs() < 0.1);
        // It covers the tip, however thin it gets there.
        let pointed = canopy(Quality::Low, |g| {
            g.set_number("taper", 1.);
            g.set_choice("wraps", "branch");
        });
        assert!(size(&pointed).1.y > trunk_top() - 0.05);
        let (_, alone) = size(&canopy(Quality::High, |g| {
            smooth(g);
            g.set_choice("wraps", "branch");
        }));
        assert!(alone.x < high.x);
        // Half the thickness has a quarter of the surface or more, with faces half as long.
        let count = |facet| canopy(Quality::High, |g| g.set_number("facet", facet)).triangles();
        assert!(count(0.3) > 2 * count(0.6));
    }
}
