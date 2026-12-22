//! Plants made of cubes, for worlds that are.
//!
//! The finished surface is laid over a grid that starts at the ground, and every cube with
//! enough surface in it is filled. Neighbours share the wind at their common corners, so no
//! gaps open between them.
use crate::{Mesh, Section, Surface, Vertex};
use tree_grow::Vec3;
use tree_grow::chance::{child, salt, share, signed};
use tree_texture::{FACES, find};

/// Cubes along the longest side of a plant. Larger plants get larger cubes.
const MOST: f32 = 200.;
const EMPTY: u32 = u32::MAX;
/// Empty, and seen from outside.
const OPEN: u32 = u32::MAX - 1;

/// What a generator brings into a cube: its area, and colour, light and wind times that area.
#[derive(Clone, Copy, Default)]
struct Share {
    generator: u32,
    area: f32,
    color: [f32; 4],
    wind: [f32; 3],
}
/// What is in a cube.
#[derive(Clone, Copy, Default)]
struct Cube {
    at: [usize; 3],
    area: f32,
    /// The generator with the largest area so far, and the one that is being added.
    most: Share,
    now: Share,
}
impl Cube {
    fn add(&mut self, generator: u32, area: f32, v: &Mix) {
        if self.now.generator != generator {
            self.settle();
            self.now = Share {
                generator,
                ..Share::default()
            };
        }
        self.area += area;
        self.now.area += area;
        for (sum, value) in self.now.color.iter_mut().zip(v.color) {
            *sum += value * area;
        }
        for (sum, value) in self.now.wind.iter_mut().zip(v.wind) {
            *sum += value * area;
        }
    }
    fn settle(&mut self) {
        if self.now.area > self.most.area {
            self.most = self.now;
        }
    }
}
/// Colour, light and wind in the middle of a triangle.
struct Mix {
    color: [f32; 4],
    wind: [f32; 3],
}

/// How cubes look.
pub struct Style {
    /// Length of their edges in metres.
    pub size: f32,
    /// How little is enough to fill one, from 0 to 1.
    pub fullness: f32,
    /// How many single cubes stand out of the foliage, from 0 to 1.
    pub ragged: f32,
    /// How much they differ in colour, from 0 to 1.
    pub tones: f32,
    /// How dark the corners between them are.
    pub shade: f32,
    /// Whether they have worn edges and grain.
    pub grain: bool,
}

/// What a generator makes, for its cubes.
#[derive(Clone, Copy, PartialEq)]
pub enum Stuff {
    Wood,
    /// Lies flat on wood.
    Moss,
    /// Single cubes may stand out of it.
    Leaves,
}

/// Makes a plant of cubes, of which `stuff` says for every generator what they are.
pub fn blocks(mesh: &Mesh, style: &Style, stuff: &[Stuff]) -> Mesh {
    let Style { size, fullness, .. } = *style;
    let [low, high] = mesh.bounds.map(Vec3::from);
    let size = size.max((high - low).max_element() / MOST);
    // Whole numbers of cubes from the origin, with an empty one all around.
    let first = (low / size).floor() - Vec3::ONE;
    let count = ((high / size).floor() - first).to_array();
    let count = count.map(|v| v as usize + 2);
    let index = |[x, y, z]: [usize; 3]| (z * count[1] + y) * count[0] + x;
    let mut grid = vec![EMPTY; count[0] * count[1] * count[2]];
    let mut cubes: Vec<Cube> = Vec::new();
    for section in &mesh.sections {
        for t in mesh.indices[section.range()].as_chunks::<3>().0 {
            let v = t.map(|i| &mesh.vertices[i as usize]);
            let [a, b, c] = v.map(|v| Vec3::from(v.position));
            let (one, two) = (b - a, c - a);
            let area = one.cross(two).length() * 0.5;
            let mix = Mix {
                color: std::array::from_fn(|i| {
                    v.iter().map(|v| f32::from(v.color[i])).sum::<f32>() / 3.
                }),
                wind: std::array::from_fn(|i| v.iter().map(|v| v.wind[i + 1]).sum::<f32>() / 3.),
            };
            let longest = one.length().max(two.length()).max((c - b).length());
            let steps = (longest / (size * 0.4)).ceil().max(1.) as usize;
            let part = area / (steps * steps) as f32;
            // The middles of equal small triangles, of which every other one points down.
            for i in 0..steps {
                for j in 0..2 * (steps - i) - 1 {
                    let turned = (j % 2) as f32;
                    let x = (i as f32 + (1. + turned) / 3.) / steps as f32;
                    let y = ((j / 2) as f32 + (1. + turned) / 3.) / steps as f32;
                    let at = (a + one * x + two * y) / size;
                    let at = (at.floor() - first).to_array().map(|v| v as usize);
                    let slot = &mut grid[index(at)];
                    if *slot == EMPTY {
                        *slot = cubes.len() as u32;
                        cubes.push(Cube {
                            at,
                            ..Cube::default()
                        });
                    }
                    cubes[*slot as usize].add(section.generator, part, &mix);
                }
            }
        }
    }
    // From two layers of leaves to a hundredth of that.
    let least = 2. * libm::powf(0.01, fullness) * size * size;
    for cube in &mut cubes {
        cube.settle();
        if cube.area < least {
            grid[index(cube.at)] = EMPTY;
        }
    }
    if style.ragged > 0. {
        // Beside a cube of foliage, never beside one that was added.
        for i in 0..cubes.len() {
            let cube = cubes[i];
            if cube.area < least || stuff[cube.most.generator as usize] != Stuff::Leaves {
                continue;
            }
            for side in 0..6 {
                let mut at = cube.at;
                at[side / 2] = at[side / 2] + 2 * (side % 2) - 1;
                // One cube has to stay empty all around.
                if (0..3).any(|k| at[k] == 0 || at[k] + 1 == count[k]) {
                    continue;
                }
                let slot = &mut grid[index(at)];
                let chance = share(name(first, at), salt("ragged"));
                if *slot == EMPTY && chance < style.ragged * 0.4 {
                    *slot = cubes.len() as u32;
                    cubes.push(Cube { at, ..cube });
                }
            }
        }
    }
    open(&mut grid, count);
    build(mesh, &cubes, (&grid, count), (first, size), (style, stuff))
}

/// A name for the cube at a place. It depends on where that is in the world alone.
fn name(first: Vec3, at: [usize; 3]) -> u64 {
    let part = |v: usize, from: f32| (v as i64 + from as i64) as u64 & 0xFFFF;
    let [x, y, z] = [
        part(at[0], first.x),
        part(at[1], first.y),
        part(at[2], first.z),
    ];
    child(salt("cube"), x | y << 16 | z << 32)
}

/// Marks what can be reached from outside, so that hollow trunks get no walls inside.
fn open(grid: &mut [u32], count: [usize; 3]) {
    let steps = [1, count[0], count[0] * count[1]];
    let mut next = vec![0_usize];
    grid[0] = OPEN;
    while let Some(i) = next.pop() {
        for step in steps {
            // Past an edge of the grid this goes on at the other side, which is outside too.
            for to in [i.checked_sub(step), i.checked_add(step)] {
                if let Some(to) = to
                    && grid.get(to) == Some(&EMPTY)
                {
                    grid[to] = OPEN;
                    next.push(to);
                }
            }
        }
    }
}

fn build(
    mesh: &Mesh,
    cubes: &[Cube],
    (grid, count): (&[u32], [usize; 3]),
    (first, size): (Vec3, f32),
    (style, stuff): (&Style, &[Stuff]),
) -> Mesh {
    let value = |[x, y, z]: [usize; 3]| grid[(z * count[1] + y) * count[0] + x];
    let filled = |at| value(at) < OPEN;
    // The wind at a corner is that of all cubes around it.
    let wind = |corner: [usize; 3]| {
        let mut sum = [0.; 3];
        let mut number = 0.;
        for i in 0..8 {
            let at = [
                corner[0] - (i & 1),
                corner[1] - (i >> 1 & 1),
                corner[2] - (i >> 2),
            ];
            if let Some(cube) = cubes.get(value(at) as usize) {
                for (sum, wind) in sum.iter_mut().zip(cube.most.wind) {
                    *sum += wind / cube.most.area;
                }
                number += 1.;
            }
        }
        sum.map(|v| v / number)
    };
    let mut out = Mesh {
        cut: mesh.cut,
        ..Mesh::default()
    };
    let mut generators: Vec<u32> = mesh.sections.iter().map(|s| s.generator).collect();
    generators.dedup();
    for generator in generators {
        let picture = match stuff[generator as usize] {
            Stuff::Wood => "block wood",
            Stuff::Moss | Stuff::Leaves => "block leaves",
        };
        let start = out.indices.len() as u32;
        // Those that were left out are still in the list, maybe with another in their place.
        let own = (cubes.iter().enumerate())
            .filter(|(i, c)| c.most.generator == generator && value(c.at) == *i as u32)
            .map(|(_, c)| c);
        for cube in own {
            let name = name(first, cube.at);
            let mut color = cube.most.color.map(|v| v / cube.most.area);
            let light = 1. + 0.5 * style.tones * signed(name, salt("tone"));
            let warm = 1. + 0.3 * style.tones * signed(name, salt("warm"));
            for (c, by) in color.iter_mut().zip([light * warm, light, light / warm]) {
                *c = (*c * by).min(255.);
            }
            for side in 0..6 {
                let (axis, up) = (side / 2, side % 2);
                let mut front = cube.at;
                front[axis] = front[axis] + 2 * up - 1;
                if value(front) != OPEN {
                    continue;
                }
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                let mut normal = [0.; 3];
                normal[axis] = 2. * up as f32 - 1.;
                // One of the faces in the picture.
                let pick = share(child(name, side as u64), salt("face"));
                let pick = (pick * (FACES * FACES) as f32) as usize;
                let faces = FACES as f32;
                let mut lights = [0.; 4];
                let base = out.vertices.len() as u32;
                for (i, (du, dv)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
                    let mut corner = cube.at;
                    corner[axis] += up;
                    corner[u] += du;
                    corner[v] += dv;
                    // Cubes that stand in front of the face and touch this corner.
                    let beside = |on_u: bool, on_v: bool| {
                        let mut at = front;
                        if on_u {
                            at[u] = at[u] + 2 * du - 1;
                        }
                        if on_v {
                            at[v] = at[v] + 2 * dv - 1;
                        }
                        filled(at)
                    };
                    let (a, b) = (beside(true, false), beside(false, true));
                    let walls = match (a, b) {
                        (true, true) => 3.,
                        _ => f32::from(u8::from(a) + u8::from(b) + u8::from(beside(true, true))),
                    };
                    lights[i] = 1. - style.shade * 0.2 * walls;
                    let place = Vec3::from(corner.map(|v| v as f32));
                    let [swing, flutter, phase] = wind(corner);
                    out.vertices.push(Vertex {
                        position: ((first + place) * size).to_array(),
                        normal,
                        uv: {
                            // Grain runs up on all four sides.
                            let (x, y) = if axis == 0 { (dv, du) } else { (du, dv) };
                            if style.grain {
                                [
                                    ((pick % FACES) + x) as f32 / faces,
                                    ((pick / FACES) + y) as f32 / faces,
                                ]
                            } else {
                                [x as f32, y as f32]
                            }
                        },
                        color: [
                            color[0].round() as u8,
                            color[1].round() as u8,
                            color[2].round() as u8,
                            (color[3] * lights[i]).round() as u8,
                        ],
                        turn: [0.; 2],
                        wind: [0., swing, flutter, phase],
                    });
                }
                // The edge between the triangles joins the corners that are more alike.
                let mut quad = if lights[0] + lights[2] >= lights[1] + lights[3] {
                    [0, 1, 2, 0, 2, 3]
                } else {
                    [1, 2, 3, 1, 3, 0]
                };
                if up == 0 {
                    quad.reverse();
                }
                out.indices.extend(quad.map(|i| base + i));
            }
        }
        let indices = start..out.indices.len() as u32;
        if !indices.is_empty() {
            out.sections.push(Section {
                generator,
                surface: Surface::Solid,
                texture: style.grain.then(|| find(picture)).flatten(),
                indices,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::{Mesh, Quality, Surface, mesh};
    use std::collections::{BTreeMap, BTreeSet, HashMap};
    use tree_grow::{Limits, Vec3, grow};
    use tree_model::Model;
    use tree_model::examples::EXAMPLES;

    fn made(name: &str, size: f32, quality: Quality) -> Mesh {
        let mut m: Model = (EXAMPLES.iter().find(|e| e.name == name).unwrap().model)();
        let root = m.root();
        let g = m.generator_mut(root).unwrap();
        g.set_choice("shading", "blocks");
        g.set_number("block", size);
        mesh(&m, &grow(&m, Limits::default()), quality)
    }

    #[test]
    fn cubes_are_closed_and_stand_on_the_grid() {
        for (name, quality, size) in [
            ("Shrub", Quality::High, 0.125),
            ("Shrub", Quality::Low, 0.25),
            ("Ivy trunk", Quality::Medium, 0.125),
        ] {
            let m = made(name, 0.125, quality);
            assert!(m.sections.len() > 1 && m.atlas.is_none());
            assert!(m.sections.iter().all(|s| s.surface == Surface::Solid));
            let mut edges: HashMap<_, i32> = HashMap::new();
            let mut volume = 0.;
            for t in m.indices.as_chunks::<3>().0 {
                let at = t.map(|i| Vec3::from(m.vertices[i as usize].position));
                volume += at[0].dot(at[1].cross(at[2])) / 6.;
                let face = (at[1] - at[0]).cross(at[2] - at[0]).normalize();
                let normal = Vec3::from(m.vertices[t[0] as usize].normal);
                assert!(face.dot(normal) > 0.99);
                let key = at.map(|p| (p / size).round().to_array().map(|v| v as i32));
                for (at, key) in at.iter().zip(key) {
                    let on = Vec3::from(key.map(|v| v as f32)) * size;
                    assert!(on.distance(*at) < 1e-4, "{at} is not on the grid");
                }
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let (a, b) = (key[a], key[b]);
                    *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
                }
            }
            assert!(edges.values().all(|n| *n == 0), "{name} has holes");
            assert!(volume > 0.);
        }
    }

    /// Corners in the same place move the same way, or there would be gaps in the wind.
    #[test]
    fn neighbours_stay_together_in_the_wind() {
        let m = made("Shrub", 0.1, Quality::High);
        let mut winds = BTreeMap::new();
        for v in &m.vertices {
            let at = v.position.map(f32::to_bits);
            assert_eq!(*winds.entry(at).or_insert(v.wind), v.wind);
        }
        assert!(m.vertices.iter().any(|v| v.wind[1] > 0.));
    }

    /// How many corners belong to pieces that hang in the air, and how many there are.
    fn floating(m: &Mesh, size: f32) -> (usize, usize) {
        let key = |i: u32| {
            let at = Vec3::from(m.vertices[i as usize].position) / size;
            at.round().to_array().map(|v| v as i32)
        };
        let mut next: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for t in m.indices.as_chunks::<3>().0 {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                next.entry(key(t[a])).or_default().insert(key(t[b]));
                next.entry(key(t[b])).or_default().insert(key(t[a]));
            }
        }
        let mut open: Vec<_> = next.keys().filter(|k| k[1] <= 0).copied().collect();
        let mut seen: BTreeSet<_> = open.iter().copied().collect();
        while let Some(at) = open.pop() {
            for to in &next[&at] {
                if seen.insert(*to) {
                    open.push(*to);
                }
            }
        }
        (next.len() - seen.len(), next.len())
    }
    #[test]
    fn little_floats() {
        for (name, size) in [
            ("Oak", 0.25),
            ("Birch", 0.25),
            ("Oak", 0.12),
            ("Spruce", 0.4),
        ] {
            let (loose, all) = floating(&made(name, size, Quality::High), size);
            assert!(all > 1000 && loose * 100 <= all, "{name}: {loose} of {all}");
        }
    }
}
