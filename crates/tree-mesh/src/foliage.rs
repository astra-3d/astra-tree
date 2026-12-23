//! Paints materials on leaves: the picture that a generator has gives the outline and the
//! relief, and the nodes of the material what is seen inside.
use crate::Quality;
use crate::graph::{Graph, Spot};
use crate::sculpt::{Mixed, Tile, blurred, in_rows, light, stored};
use std::sync::{Arc, Mutex, PoisonError};
use tree_grow::Vec3;
use tree_grow::chance::salt;
use tree_model::Generator;
use tree_model::material::{Material, Node};
use tree_texture::{LEAVES, Photo, Texture};

/// Leaves are small, so every size in a material counts a tenth on them: patches of 30 cm on
/// bark are 3 cm large on a leaf.
const FINER: f32 = 10.;
/// How deep the veins of a leaf are, in metres before they are made finer.
const VEINS: f32 = 0.006;
/// What counts as a part of the leaf, of 255.
const SOLID: u8 = 100;
/// How bright the brightest are, compared to the mean.
const BRIGHT: f32 = 5.;

/// The picture of a generator of leaves in its material. The last ones are kept, for a plant is
/// built again with every change of anything.
pub fn picture(g: &Generator, material: &Material, quality: Quality) -> Option<Photo> {
    type Kept = (Photo, Material, u32, usize, Photo);
    static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());
    const MOST: usize = 8;
    let photo = g.texture().filter(|t| t.leaf)?;
    let material = material.painted();
    let halvings = match quality {
        Quality::Cinematic | Quality::High => 0,
        Quality::Medium => 1,
        Quality::Low | Quality::Billboard => 2,
    };
    let size = g.number("size");
    let lock = || KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let same =
        |k: &Kept| (k.2, k.3) == (size.to_bits(), halvings) && k.1 == material && k.0 == photo;
    if let Some(known) = lock().iter().find(|k| same(k)) {
        return Some(known.4.clone());
    }
    let made = Photo::Own(paint(&photo, &material, size, halvings).into());
    let mut kept = lock();
    if kept.len() == MOST {
        kept.remove(0);
    }
    kept.push((photo, material, size.to_bits(), halvings, made.clone()));
    Some(made)
}

/// What there is to know about the place of a pixel on its leaf.
struct Outline {
    /// 0 in the middle, 1 at the edge.
    edge: Vec<f32>,
    /// The first and the last row of each leaf, its middle, and how far that is from the
    /// farthest pixel, in pixels.
    leaves: Vec<([f32; 2], [f32; 2], f32)>,
}
impl Outline {
    fn new(pixels: &[[u8; 4]], side: usize) -> Self {
        // Steps to the nearest empty pixel, first from above and then from below.
        let mut far: Vec<f32> = (pixels.iter())
            .map(|p| if p[3] < SOLID { 0. } else { 1e6 })
            .collect();
        const NEAR: [(isize, isize, f32); 4] = [
            (-1, 0, 1.),
            (0, -1, 1.),
            (-1, -1, std::f32::consts::SQRT_2),
            (1, -1, std::f32::consts::SQRT_2),
        ];
        for back in [false, true] {
            for k in 0..side * side {
                let i = if back { side * side - 1 - k } else { k };
                let (x, y) = ((i % side) as isize, (i / side) as isize);
                for (dx, dy, step) in NEAR {
                    let (dx, dy) = if back { (-dx, -dy) } else { (dx, dy) };
                    let (x, y) = (x + dx, y + dy);
                    let inside = 0..side as isize;
                    let there = if inside.contains(&x) && inside.contains(&y) {
                        far[y as usize * side + x as usize]
                    } else {
                        0.
                    };
                    far[i] = far[i].min(there + step);
                }
            }
        }
        let cell = side / LEAVES;
        let leaves: Vec<_> = (0..LEAVES * LEAVES)
            .map(|leaf| {
                let of = move |i: usize| {
                    let (x, y) = (
                        leaf % LEAVES * cell + i % cell,
                        leaf / LEAVES * cell + i / cell,
                    );
                    y * side + x
                };
                let all = || (0..cell * cell).filter(move |i| pixels[of(*i)][3] >= SOLID);
                let (mut sum, mut count, mut rows) = ([0_f64; 2], 0_f64, [cell, 0]);
                let mut most = 1_f32;
                for i in all() {
                    let (x, y) = (i % cell, i / cell);
                    sum = [sum[0] + x as f64, sum[1] + y as f64];
                    count += 1.;
                    rows = [rows[0].min(y), rows[1].max(y)];
                    most = most.max(far[of(i)]);
                }
                let middle = sum.map(|s| (s / count.max(1.)) as f32);
                let away = |i: usize| {
                    let (x, y) = ((i % cell) as f32 - middle[0], (i / cell) as f32 - middle[1]);
                    (x * x + y * y).sqrt()
                };
                let reach = all().map(away).fold(1., f32::max);
                for i in 0..cell * cell {
                    let far = &mut far[of(i)];
                    *far = 1. - *far / most;
                }
                (rows.map(|r| r as f32), middle, reach)
            })
            .collect();
        Self { edge: far, leaves }
    }
}

fn halved(pixels: &[[u8; 4]], side: usize) -> Vec<[u8; 4]> {
    let half = side / 2;
    let mean = |i: usize| {
        let (x, y) = (i % half * 2, i / half * 2);
        let four = [0, 1, side, side + 1].map(|k| pixels[y * side + x + k]);
        [0, 1, 2, 3].map(|c| (four.iter().map(|p| u32::from(p[c])).sum::<u32>() / 4) as u8)
    };
    (0..half * half).map(mean).collect()
}

/// The veins of a leaf stand out by being lighter or darker than what is around them.
fn own(photo: &Photo, pixels: &[[u8; 4]], side: usize) -> Tile {
    let table: Vec<f32> = (0..256).map(|i| light(i as f32 / 255.)).collect();
    let color: Vec<[f32; 4]> = (pixels.iter())
        .map(|p| {
            let [r, g, b] = [0, 1, 2].map(|i| table[usize::from(p[i])] / photo.level);
            [r, g, b, 0.9]
        })
        .collect();
    let bright: Vec<f32> = (color.iter().zip(pixels))
        .map(|(c, p)| {
            if p[3] < SOLID {
                1.
            } else {
                c[0] * 0.21 + c[1] * 0.72 + c[2] * 0.07
            }
        })
        .collect();
    let around = blurred(&bright, side, side / 48, false);
    let height = (bright.iter().zip(&around))
        .map(|(b, a)| [(0.6 + 0.9 * (b - a)).clamp(0., 1.), 1.])
        .collect();
    Tile::made(side, color, height, VEINS)
}

/// Leaves that are ready to be painted.
struct Canvas<'a> {
    pixels: &'a [[u8; 4]],
    side: usize,
    outline: Outline,
    own: Arc<Tile>,
    /// Metres that a leaf is long, and a pixel wide and high.
    long: f32,
    wide: f32,
    tall: f32,
}
impl<'a> Canvas<'a> {
    fn new(photo: &'a Photo, size: f32, halvings: usize) -> Self {
        let side = photo.side() >> halvings;
        let pixels = &photo.pixels()[halvings];
        let long = size.max(1e-3) * FINER;
        let tall = long / (side / LEAVES) as f32;
        Self {
            pixels,
            side,
            outline: Outline::new(pixels, side),
            own: Arc::new(own(photo, pixels, side)),
            long,
            wide: tall * photo.wide,
            tall,
        }
    }
    fn graph(&self, photo: &Photo, order: &[&Node]) -> Graph {
        let tile = |other: Photo, metres: f32| {
            if other == *photo {
                return self.own.clone();
            }
            let pixels = other.side() as f32 / metres * self.tall;
            let halvings = (0..6).take_while(|i| pixels > 1.6 * (1 << i) as f32);
            Tile::kept(Some(&other), halvings.count())
        };
        let about = (salt("leaf"), 1., self.long / 9., false);
        Graph::new(order, Some(photo), tile, about)
    }
    fn leaf(&self, x: usize, y: usize) -> usize {
        let cell = self.side / LEAVES;
        y / cell * LEAVES + x / cell
    }
    fn spot(&self, x: usize, y: usize) -> Spot {
        let cell = self.side / LEAVES;
        let leaf = self.leaf(x, y);
        let (rows, middle, reach) = &self.outline.leaves[leaf];
        let (u, v) = ((x % cell) as f32, (y % cell) as f32);
        let up = (rows[1] - v) / (rows[1] - rows[0]).max(1.);
        let off = [u - middle[0], v - middle[1]];
        let across = (u - cell as f32 / 2.) * self.wide;
        Spot {
            // Each leaf is somewhere else, so no two are alike.
            at: Vec3::new(across, up * self.long, 41. * (leaf + 1) as f32),
            height: up * self.long,
            angle: across,
            far: 1.,
            up: 0.,
            hollow: 0.,
            part: [
                self.outline.edge[y * self.side + x],
                up.clamp(0., 1.),
                1. - ((off[0] * off[0] + off[1] * off[1]).sqrt() / reach).min(1.),
            ],
        }
    }
    /// A texture at one place: that of the leaf fits it, others lie across it.
    fn lay(&self, x: usize, y: usize, spot: &Spot) -> impl Fn(&Tile, f32) -> Mixed {
        let from = self.leaf(x, y) as f32 * 0.37;
        let at = [spot.at.x, spot.at.y];
        move |tile, metres| {
            if std::ptr::eq(tile, &raw const *self.own) {
                return self.own.pixel(y * self.side + x);
            }
            tile.place(at.map(|v| v / metres + from), metres)
        }
    }
}

/// What every node makes on the first leaf of a picture: how many pixels a small square around it
/// is wide, the nodes at each of them, how solid each is, and how many metres the square is wide.
pub type Sketch = (usize, Vec<Vec<Mixed>>, Option<Vec<u8>>, f32);
/// Paints the nodes for their pictures.
pub fn sketch(photo: &Photo, order: &[&Node], size: f32) -> Sketch {
    const SIDE: usize = 128;
    let levels = photo.pixels().len();
    let halvings = (0..levels - 1).take_while(|i| photo.side() >> i > SIDE * LEAVES);
    let canvas = Canvas::new(photo, size, halvings.count());
    let graph = canvas.graph(photo, order);
    let cell = canvas.side / LEAVES;
    let each = in_rows(cell, |y| {
        let row = (0..cell).map(|x| {
            let spot = canvas.spot(x, y);
            graph.each(&spot, canvas.lay(x, y, &spot))
        });
        row.collect()
    });
    let solid = (0..cell * cell).map(|i| canvas.pixels[i / cell * canvas.side + i % cell][3]);
    (cell, each, Some(solid.collect()), canvas.long)
}

fn paint(photo: &Photo, material: &Material, size: f32, halvings: usize) -> Texture {
    let halvings = halvings.min(photo.pixels().len() - 1);
    let mut normals = photo.normal_pixels();
    (0..halvings).for_each(|i| normals = halved(&normals, photo.side() >> i));
    let canvas = Canvas::new(photo, size, halvings);
    let graph = canvas.graph(photo, &material.order());
    let Canvas {
        pixels,
        side,
        wide,
        tall,
        ..
    } = canvas;
    let (outline, own) = (&canvas.outline, &canvas.own);

    let mixed: Vec<Mixed> = in_rows(side, |y| {
        let row = (0..side).map(|x| {
            let i = y * side + x;
            // Nobody sees what is far from the leaf.
            if pixels[i][3] == 0 && outline.edge[i] >= 1. && !beside(pixels, side, x, y) {
                return own.pixel(i);
            }
            let spot = canvas.spot(x, y);
            graph.mix(&spot, &[(0, 0.); 4], canvas.lay(x, y, &spot))
        });
        row.collect()
    });

    let mut sum = [0_f64; 3];
    let mut count = 0_f64;
    for (m, p) in mixed.iter().zip(pixels).filter(|m| m.1[3] >= SOLID) {
        let part = f64::from(p[3]) / 255.;
        (0..3).for_each(|i| sum[i] += f64::from(m.color[i]) * part);
        count += part;
    }
    let mean = sum.map(|s| ((s / count.max(1.)) as f32).max(1e-4));
    let table: Vec<u8> = (0..=4096)
        .map(|i| (stored(i as f32 / 4096.) * 255.).round() as u8)
        .collect();
    let empty = table[(4096. / BRIGHT) as usize];
    let color = (mixed.iter().zip(pixels).enumerate())
        .map(|(i, (m, p))| {
            // What is empty has the mean colour, or edges would get dark at a distance.
            if p[3] == 0 && !beside(pixels, side, i % side, i / side) {
                return [empty, empty, empty, 0];
            }
            let [r, g, b] = [0, 1, 2]
                .map(|i| table[(m.color[i] / mean[i] / BRIGHT * 4096.).clamp(0., 4096.) as usize]);
            [r, g, b, p[3]]
        })
        .collect();
    // What the material adds to the relief that the leaf has.
    let added: Vec<f32> = (mixed.iter().enumerate())
        .map(|(i, m)| m.high - own.pixel(i).high * crate::sculpt::DEPTH)
        .collect();
    let normal = in_rows(side, |y| {
        let row = (0..side).map(|x| {
            let i = y * side + x;
            if pixels[i][3] == 0 {
                return normals[i];
            }
            let at = |x: usize, y: usize| {
                let k = y.min(side - 1) * side + x.min(side - 1);
                // The edge of a leaf is no cliff.
                added[if pixels[k][3] < SOLID { i } else { k }]
            };
            let slope = |a: f32, b: f32, size: f32| ((a - b) / (2. * size)).clamp(-2., 2.);
            let across = slope(at(x + 1, y), at(x.saturating_sub(1), y), wide);
            let along = slope(at(x, y.saturating_sub(1)), at(x, y + 1), tall);
            let from = [0, 1, 2].map(|c| f32::from(normals[i][c]) / 127.5 - 1.);
            let n = Vec3::new(from[0], from[1], from[2].max(0.05));
            let n = Vec3::new(n.x - across * n.z, n.y - along * n.z, n.z);
            let n = n.normalize_or(Vec3::Z) * 127.5 + Vec3::splat(127.5);
            [n.x as u8, n.y as u8, n.z as u8, 255]
        });
        row.collect()
    });
    let surface = (mixed.iter())
        .map(|m| [m.open, m.rough, 0., 0.5].map(|v| (v.clamp(0., 1.) * 255.).round() as u8))
        .collect();
    let mean = mean.map(|m| (stored(m.min(1.)) * 255.).round() as u8);
    let look = (mean, 1. / BRIGHT);
    Texture::made("leaf", side, [color, normal, surface], look, 0.).cut(photo.wide)
}

/// Whether there is some leaf within a few pixels.
fn beside(pixels: &[[u8; 4]], side: usize, x: usize, y: usize) -> bool {
    [
        (0, 1),
        (1, 0),
        (0, -1),
        (-1, 0),
        (0, 3),
        (3, 0),
        (0, -3),
        (-3, 0),
    ]
    .into_iter()
    .any(|(dx, dy): (isize, isize)| {
        let at = (x.checked_add_signed(dx), y.checked_add_signed(dy));
        matches!(at, (Some(x), Some(y)) if x < side && y < side && pixels[y * side + x][3] > 0)
    })
}

#[cfg(test)]
mod tests {
    use crate::{Mesh, Quality, Surface, mesh};
    use tree_grow::{Limits, grow};
    use tree_model::material::{Material, Step};
    use tree_model::properties::Holds;
    use tree_model::{Kind, Model, Value};

    /// A twig with leaves in this material.
    fn wearing(material: Option<Material>, style: &str) -> Mesh {
        let mut model = Model::new("");
        let id = material.map(|m| model.add_material(m).unwrap());
        let twig = model.add(Kind::Branch, "", model.root()).unwrap();
        let leaf = model.add(Kind::Leaf, "", twig).unwrap();
        let g = model.generator_mut(leaf).unwrap();
        g.set_number("count", 12.);
        g.set_choice("texture", "maple");
        g.set_choice("style", style);
        g.material = id;
        mesh(&model, &grow(&model, Limits::default()), Quality::Low)
    }
    fn colors(m: &Mesh) -> [f32; 3] {
        let leaves = m.sections.iter().find(|s| s.surface == Surface::Card);
        leaves
            .unwrap()
            .texture
            .as_ref()
            .unwrap()
            .mean
            .map(f32::from)
    }

    /// Its own picture through `step`, with a second colour where that is a mask.
    fn through(step: Step) -> (Material, tree_model::material::NodeId) {
        let mut m = Material::own("");
        let own = m.nodes()[1].id;
        let id = m.add(step).unwrap();
        let output = m.output().id;
        match step {
            Step::Blend | Step::Settle => {
                let moss = m.add(Step::Scan).unwrap();
                let [a, b] = if step == Step::Blend {
                    ["first", "second"]
                } else {
                    ["on", "top"]
                };
                m.connect(id, a, Some(own)).unwrap();
                m.connect(id, b, Some(moss)).unwrap();
                m.connect(output, "layer", Some(id)).unwrap();
            }
            Step::Scan | Step::Plain | Step::Own | Step::Adjust => {
                if step == Step::Adjust {
                    m.connect(id, "layer", Some(own)).unwrap();
                }
                m.connect(output, "layer", Some(id)).unwrap();
            }
            _ => {
                let blend = m.add(Step::Blend).unwrap();
                let plain = m.add(Step::Plain).unwrap();
                m.node_mut(blend).unwrap().set("share", Value::Number(1.));
                for (key, from) in [("first", own), ("second", plain), ("mask", id)] {
                    m.connect(blend, key, Some(from)).unwrap();
                }
                m.connect(output, "layer", Some(blend)).unwrap();
            }
        }
        (m, id)
    }

    /// Without another node, a leaf in a material looks like one without.
    #[test]
    fn the_own_picture_stays_as_it_is() {
        let (bare, worn) = (
            colors(&wearing(None, "outline")),
            colors(&wearing(Some(Material::own("")), "outline")),
        );
        for i in 0..3 {
            assert!((bare[i] - worn[i]).abs() < 6., "{bare:?} {worn:?}");
        }
    }

    #[test]
    fn nodes_change_leaves() {
        // Leaves have no upper side and no hollows, and what is mixed needs two inputs.
        for step in Step::ALL {
            if matches!(step, Step::Output | Step::Combine) {
                continue;
            }
            let (base, id) = through(step);
            let before = wearing(Some(base.clone()), "outline");
            assert!(
                before != wearing(Some(Material::own("")), "outline")
                    || step == Step::Own
                    || step == Step::Adjust,
                "{step:?}"
            );
            for p in step.properties() {
                let mut m = base.clone();
                let node = m.node_mut(id).unwrap();
                match p.holds {
                    Holds::Number { range, .. } => {
                        // The colour is only seen with some tint.
                        node.set("tint", Value::Number(0.5));
                        let now = node.number(p.key);
                        let to = if now * 1.6 > range.1 {
                            now * 0.5
                        } else {
                            now * 1.6
                        };
                        node.set(p.key, Value::Number(to));
                    }
                    Holds::Choice(names) => node.set(p.key, Value::Text(names[1].into())),
                    Holds::Color(_) => {
                        node.set("tint", Value::Number(0.5));
                        node.set(p.key, Value::Text("#2040a0".into()));
                    }
                }
                let after = wearing(Some(m), "outline");
                assert!(after != before, "{} of {step:?}", p.key);
            }
        }
    }

    /// Pictures of cards show leaves in their material too.
    #[test]
    fn cards_show_the_material() {
        let mut blue = Material::own("");
        let id = blue.nodes()[1].id;
        let node = blue.node_mut(id).unwrap();
        node.set("tint", Value::Number(1.));
        node.set("color", Value::Text("#2030d0".into()));
        let mean = |m: &Mesh| {
            let all = &m.atlas.as_ref().unwrap().color;
            let seen = all.iter().filter(|p| p[3] > 200);
            seen.fold([0_u64; 3], |s, p| [0, 1, 2].map(|i| s[i] + u64::from(p[i])))
        };
        let [r, _, b] = mean(&wearing(Some(blue), "card"));
        assert!(b > r * 2, "{r} {b}");
        let [r, _, b] = mean(&wearing(None, "card"));
        assert!(b < r, "{r} {b}");
    }
}
