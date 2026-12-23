//! Paints materials: every node is worked out for one place of the bark after the other.
use crate::noise::quick as noise;
use crate::sculpt::{DEPTH, Mixed, Tile, in_rows, light, step};
use std::sync::Arc;
use tree_grow::Vec3;
use tree_grow::chance::child;
use tree_model::material::{MAX_NODES, Node, PARTS, Step};
use tree_texture::Photo;

/// A place on the bark, and what nodes ask about it.
pub struct Spot {
    pub at: Vec3,
    /// Metres above the ground, or along a branch.
    pub height: f32,
    pub angle: f32,
    /// How far the bark is from the middle.
    pub far: f32,
    /// How much it looks up, from -1 to 1.
    pub up: f32,
    /// How much lower than its surroundings it is, from -1 to 1.
    pub hollow: f32,
    /// How near it is to the edge of a leaf, to its tip and to its middle, from 0 to 1.
    pub part: [f32; 3],
}

/// Where an input comes from: a place among the steps before.
type From = Option<usize>;

enum Work {
    Scan {
        tile: Arc<Tile>,
        base: [f32; 3],
        size: f32,
        depth: f32,
        even: f32,
    },
    Plain {
        color: [f32; 3],
        rough: f32,
        grain: f32,
    },
    Blend([From; 3], f32, f32),
    Settle([From; 3], f32, f32),
    Adjust([From; 2], [f32; 4]),
    Noise {
        key: u64,
        size: f32,
        amount: f32,
        soft: f32,
    },
    Place(From, usize, f32, f32),
    Part(usize, f32, f32),
    Marks {
        key: u64,
        size: f32,
        thin: f32,
        amount: f32,
        soft: f32,
    },
    Combine([From; 2], usize),
}

/// A material that is ready to be painted.
pub struct Graph {
    /// Each with how deep its bark is, in metres.
    works: Vec<(Work, f32)>,
    /// What changes slowly, at every corner of the net. Empty for what does not.
    slow: Vec<Vec<f32>>,
    last: From,
    key: u64,
    radius: f32,
    /// It has no foot.
    endless: bool,
}

/// How much of something there is where `v` goes from 0 to 1: none of it at an amount of 0, and
/// everything at 1.
fn reach(v: f32, amount: f32, soft: f32) -> f32 {
    let wide = 0.01 + 0.4 * soft;
    let edge = (1. + wide) - amount * (1. + 2. * wide);
    step(edge - wide, edge + wide, v)
}

fn grey([r, g, b]: [f32; 3]) -> f32 {
    r * 0.21 + g * 0.72 + b * 0.07
}

impl Graph {
    /// `order` are the nodes, each after its inputs and the output last. `own_photo` is the
    /// texture of the generator, `cover` is how many metres a scan covers, and `tile` prepares
    /// one for a size in metres.
    pub fn new(
        order: &[&Node],
        own_photo: Option<&Photo>,
        tile: impl Fn(Photo, f32) -> Arc<Tile>,
        (key, cover, radius, endless): (u64, f32, f32, bool),
    ) -> Self {
        let from = |n: &Node, key: &str| -> From {
            let id = n.input(key)?;
            order.iter().position(|o| o.id == id)
        };
        let mut works: Vec<(Work, f32)> = Vec::new();
        for n in order {
            let own = child(key ^ 0x4d41, u64::from(n.id.0));
            let linear = |c: [u8; 3]| c.map(|v| light(f32::from(v) / 255.));
            let deep = |f: From| f.map_or(0., |i| works[i].1);
            let work = match n.step {
                Step::Output => break,
                Step::Own if own_photo.is_none() => {
                    let plain = Work::Plain {
                        color: linear(n.color("color")),
                        rough: 0.9,
                        grain: 0.1 * n.number("depth"),
                    };
                    (plain, 0.0004 * n.number("depth"))
                }
                Step::Scan | Step::Own => {
                    let (photo, size) = match own_photo {
                        Some(own) if n.step == Step::Own => (own.clone(), 1.),
                        _ => {
                            let photo = tree_texture::find(n.choice("scan"));
                            let photo = photo.expect("a test looks for every scan");
                            (photo, n.number("size"))
                        }
                    };
                    let (mean, to, tint) = (photo.mean, n.color("color"), n.number("tint"));
                    let mix = |i: usize| {
                        let (a, b) = (f32::from(mean[i]), f32::from(to[i]));
                        light((a + (b - a) * tint) / 255.)
                    };
                    let (size, depth) = (cover * size, n.number("depth"));
                    let tile = tile(photo, size);
                    let deep = tile.deep * size * DEPTH * depth;
                    let base = [mix(0), mix(1), mix(2)];
                    let scan = Work::Scan {
                        tile,
                        base,
                        size,
                        depth,
                        even: if n.step == Step::Scan {
                            n.number("even")
                        } else {
                            0.
                        },
                    };
                    (scan, deep)
                }
                Step::Plain => {
                    let grain = n.number("grain");
                    let plain = Work::Plain {
                        color: linear(n.color("color")),
                        rough: n.number("rough"),
                        grain,
                    };
                    (plain, 0.004 * grain)
                }
                Step::Blend => {
                    let of = ["first", "second", "mask"].map(|k| from(n, k));
                    let work = Work::Blend(of, n.number("share"), n.number("soft"));
                    (work, deep(of[0]).max(deep(of[1])))
                }
                Step::Settle => {
                    let of = ["on", "top", "mask"].map(|k| from(n, k));
                    let thick = n.number("thick") / 1000.;
                    let work = Work::Settle(of, n.number("amount"), thick);
                    (work, deep(of[0]).max(thick))
                }
                Step::Adjust => {
                    let of = ["layer", "mask"].map(|k| from(n, k));
                    let by = ["light", "colorful", "depth", "rough"].map(|k| n.number(k));
                    (Work::Adjust(of, by), deep(of[0]) * by[2].max(1.))
                }
                Step::Noise => {
                    let work = Work::Noise {
                        key: own,
                        size: n.number("size"),
                        amount: n.number("amount"),
                        soft: n.number("soft"),
                    };
                    (work, 0.)
                }
                Step::Place => {
                    let places = tree_model::material::PLACES;
                    let which = places.iter().position(|p| *p == n.choice("where"));
                    let (amount, soft) = (n.number("amount"), n.number("soft"));
                    let of = from(n, "layer");
                    (Work::Place(of, which.unwrap_or(0), amount, soft), 0.)
                }
                Step::Part => {
                    let which = PARTS.iter().position(|p| *p == n.choice("where"));
                    let (amount, soft) = (n.number("amount"), n.number("soft"));
                    (Work::Part(which.unwrap_or(0), amount, soft), 0.)
                }
                Step::Marks => {
                    let work = Work::Marks {
                        key: own,
                        size: n.number("size"),
                        thin: n.number("thin"),
                        amount: n.number("amount"),
                        soft: n.number("soft"),
                    };
                    (work, 0.)
                }
                Step::Combine => {
                    let of = ["first", "second"].map(|k| from(n, k));
                    let hows = tree_model::material::COMBINES;
                    let how = hows.iter().position(|h| *h == n.choice("how"));
                    (Work::Combine(of, how.unwrap_or(0)), 0.)
                }
            };
            works.push(work);
        }
        Self {
            slow: Vec::new(),
            last: order.last().and_then(|output| from(output, "layer")),
            works,
            key,
            radius,
            endless,
        }
    }
    /// How deep the finished bark is, in metres.
    pub fn deep(&self) -> f32 {
        self.last.map_or(0., |i| self.works[i].1)
    }

    /// Works out what changes slowly for the corners of a net, `cell` metres apart, so that
    /// pixels only look between them.
    pub fn prepare(&mut self, corners: &[Spot], cell: f32) {
        self.slow = (self.works.iter())
            .map(|(work, _)| {
                let slow: Box<dyn Fn(&Spot) -> f32 + Sync> = match work {
                    // Its finest part needs some corners from one patch to the next.
                    Work::Noise { key, size, .. } if size / 6.1 > cell * 3. => {
                        Box::new(|s| patches(*key, s.at / *size))
                    }
                    Work::Place(_, 0, ..) => Box::new(|s| self.foot(s)),
                    // Lines come in groups, as bark grows in some years more than in others.
                    Work::Marks { key, size, .. } if size * 2.5 > cell * 3. => {
                        Box::new(|s| gathered(*key, *size, s))
                    }
                    _ => return Vec::new(),
                };
                in_rows(corners.len(), |i| vec![slow(&corners[i])])
            })
            .collect();
    }
    fn foot(&self, spot: &Spot) -> f32 {
        if self.endless {
            return 0.;
        }
        let ragged = noise(self.key ^ 33, spot.at / (0.6 * self.radius));
        libm::expf(-spot.height.max(0.) / (3. * self.radius)) * (1. + 0.25 * ragged)
    }

    /// Works out one place. `corners` are those of the net around it with their shares, and
    /// `lay` lays a scan that covers so many metres over the bark, with colours compared to its
    /// mean and heights in metres.
    pub fn mix(
        &self,
        spot: &Spot,
        corners: &[(usize, f32); 4],
        lay: impl Fn(&Tile, f32) -> Mixed,
    ) -> Mixed {
        // Most materials are small, and room for the largest takes time to clear.
        if self.works.len() <= FEW {
            Place::<_, FEW>::new(self, spot, corners, lay).finished()
        } else {
            Place::<_, MAX_NODES>::new(self, spot, corners, lay).finished()
        }
    }
    /// What every node makes at one place, and then the output. Masks are grey.
    pub fn each(&self, spot: &Spot, lay: impl Fn(&Tile, f32) -> Mixed) -> Vec<Mixed> {
        let mut place = Place::<_, MAX_NODES>::new(self, spot, &[(0, 0.); 4], lay);
        let mut out: Vec<Mixed> = (self.works.iter().enumerate())
            .map(|(i, (work, _))| match work {
                Work::Noise { .. }
                | Work::Place(..)
                | Work::Part(..)
                | Work::Marks { .. }
                | Work::Combine(..) => Mixed {
                    color: [light(place.mask(Some(i))); 3],
                    ..NOTHING
                },
                _ => place.layer(Some(i)).unwrap_or(NOTHING),
            })
            .collect();
        out.push(place.finished());
        out
    }
}

/// Patches of three sizes, from 0 to 1.
fn patches(key: u64, at: Vec3) -> f32 {
    let n = noise(key, at + Vec3::splat(400.))
        + 0.5 * noise(key ^ 1, at * 2.3 + Vec3::splat(300.))
        + 0.2 * noise(key ^ 2, at * 6.1 + Vec3::splat(200.));
    0.5 + 0.55 * n
}
fn gathered(key: u64, size: f32, spot: &Spot) -> f32 {
    let (sin, cos) = libm::sincosf(spot.angle);
    let at = Vec3::new(cos, sin, spot.height / (size * 2.5));
    noise(key ^ 5, at + Vec3::splat(600.))
}

/// The nodes of a small material.
const FEW: usize = 24;
/// What is seen where nothing is connected.
const NOTHING: Mixed = Mixed {
    color: [0.18; 3],
    rough: 0.9,
    open: 1.,
    high: 0.,
};

/// One place that is being worked out, from the output back. What cannot be seen there is never
/// asked for.
struct Place<'a, L, const N: usize> {
    graph: &'a Graph,
    spot: &'a Spot,
    corners: &'a [(usize, f32); 4],
    lay: L,
    layers: [Option<Mixed>; N],
    masks: [Option<f32>; N],
}
impl<'a, L: Fn(&Tile, f32) -> Mixed, const N: usize> Place<'a, L, N> {
    fn new(graph: &'a Graph, spot: &'a Spot, corners: &'a [(usize, f32); 4], lay: L) -> Self {
        Self {
            graph,
            spot,
            corners,
            lay,
            layers: [None; N],
            masks: [None; N],
        }
    }
    fn finished(mut self) -> Mixed {
        self.layer(self.graph.last).unwrap_or(NOTHING)
    }
    fn deep(&self, from: From) -> f32 {
        from.map_or(0., |i| self.graph.works[i].1).max(0.002)
    }
    fn slow(&self, i: usize) -> Option<f32> {
        let of = self.graph.slow.get(i).filter(|s| !s.is_empty())?;
        Some(self.corners.iter().map(|(k, part)| of[*k] * part).sum())
    }
    fn layer(&mut self, from: From) -> Option<Mixed> {
        let i = from?;
        if self.layers[i].is_none() {
            self.layers[i] = Some(self.make(i));
        }
        self.layers[i]
    }
    fn make(&mut self, i: usize) -> Mixed {
        let graph = self.graph;
        match &graph.works[i].0 {
            Work::Scan {
                tile,
                base,
                size,
                depth,
                even,
            } => {
                let mut m = (self.lay)(tile, *size);
                let grey = grey(m.color);
                m.color = m.color.map(|c| c + (grey - c) * even);
                (0..3).for_each(|k| m.color[k] *= base[k]);
                m.high *= DEPTH * depth;
                m
            }
            Work::Plain {
                color,
                rough,
                grain,
            } => {
                let at = self.spot.at;
                let n = |k: u64, fine: f32| noise(graph.key ^ k, at * fine + Vec3::splat(900.));
                let bumps = if *grain > 0. {
                    grain * (0.6 * n(31, 70.) + 0.4 * n(32, 190.))
                } else {
                    0.
                };
                Mixed {
                    color: color.map(|c| c * (1. + 0.6 * bumps)),
                    rough: *rough,
                    open: 1.,
                    high: 0.004 * bumps,
                }
            }
            Work::Blend([first, second, by], share, soft) => {
                const LEAD: f32 = 0.7;
                let much = match (first, second) {
                    (Some(_), Some(_)) => share * self.mask(*by),
                    (None, _) => 1.,
                    (_, None) => 0.,
                };
                if much <= 0. || much >= 1. {
                    let seen = if much <= 0. { first } else { second };
                    return self.layer(*seen).unwrap_or(NOTHING);
                }
                let a = self.layer(*first).unwrap_or(NOTHING);
                let b = self.layer(*second).unwrap_or(NOTHING);
                let wide = 0.04 + soft;
                let gap = (b.high - a.high) / self.deep(*first).max(self.deep(*second));
                let much = (much * 2. - 1.) * (LEAD + wide);
                let part = step(-wide, wide, much + gap.clamp(-1., 1.) * LEAD);
                a.toward(&b, part)
            }
            Work::Settle([on, top, by], amount, thick) => {
                let ground = self.layer(*on).unwrap_or(NOTHING);
                let deep = self.deep(*on);
                let much = if top.is_some() {
                    amount * self.mask(*by)
                } else {
                    0.
                };
                // It has a level like water, which is higher in hollows.
                let level = deep * (1.9 * much - 0.9 + 0.15 * self.spot.hollow);
                let most = level + 0.3 * self.deep(*top) - ground.high;
                if much <= 0. || most <= 0. {
                    return ground;
                }
                let top = self.layer(*top).unwrap_or(NOTHING);
                let over = level + 0.3 * top.high - ground.high;
                let lies = step(0., 0.12 * deep, over) * (much * 20.).min(1.);
                // It is never thicker than it should be.
                let over = over.max(0.);
                let rise = thick * over / (thick + over).max(1e-6);
                let mut m = ground.toward(&top, lies);
                m.high = ground.high + rise * lies;
                m
            }
            Work::Adjust([layer, by], [bright, colorful, depth, rough]) => {
                let from = self.layer(*layer).unwrap_or(NOTHING);
                let grey = grey(from.color);
                let to = Mixed {
                    color: (from.color).map(|c| (grey + (c - grey) * colorful).max(0.) * bright),
                    rough: (from.rough * rough).min(1.),
                    open: from.open,
                    high: from.high * depth,
                };
                from.toward(&to, self.mask(*by))
            }
            _ => NOTHING,
        }
    }
    /// Without a mask it is everywhere.
    fn mask(&mut self, from: From) -> f32 {
        let Some(i) = from else { return 1. };
        if let Some(known) = self.masks[i] {
            return known;
        }
        let made = self.cover(i);
        self.masks[i] = Some(made);
        made
    }
    fn cover(&mut self, i: usize) -> f32 {
        let (graph, spot) = (self.graph, self.spot);
        match &graph.works[i].0 {
            Work::Noise {
                key,
                size,
                amount,
                soft,
            } => {
                let v = self.slow(i);
                let v = v.unwrap_or_else(|| patches(*key, spot.at / *size));
                reach(v.clamp(0., 1.), *amount, *soft)
            }
            Work::Place(layer, which, amount, soft) => {
                let v = match which {
                    0 => self.slow(i).unwrap_or_else(|| graph.foot(spot)),
                    1 | 2 => {
                        // The middle of a scan is a bit above the middle of its depth.
                        let deep = self.deep(*layer);
                        let high = self
                            .layer(*layer)
                            .map(|l| (l.high / deep + 0.6).clamp(0., 1.));
                        match high {
                            Some(h) if *which == 1 => 1. - h,
                            other => other.unwrap_or(0.),
                        }
                    }
                    3 => 0.5 + 0.5 * spot.up,
                    _ => 0.5 + 0.5 * spot.hollow,
                };
                reach(v.clamp(0., 1.), *amount, *soft)
            }
            Work::Part(which, amount, soft) => reach(spot.part[*which], *amount, *soft),
            Work::Marks {
                key,
                size,
                thin,
                amount,
                soft,
            } => {
                let group = self.slow(i);
                let group = group.unwrap_or_else(|| gathered(*key, *size, spot));
                // Around the trunk they go on over the seam.
                let (sin, cos) = libm::sincosf(spot.angle);
                let around = Vec3::new(cos * spot.far, sin * spot.far, 0.) / *size;
                // They waver, and their ends are torn.
                let tear =
                    |k: u64, fine: f32| noise(key ^ k, spot.at * (fine / size) + Vec3::splat(800.));
                let waver = 0.5 * tear(6, 1.5) + 0.35 * tear(7, 5.);
                let line = |k: u64, wide: f32| {
                    let high = (spot.height * thin / size + waver) * wide;
                    noise(key ^ k, around * wide + Vec3::new(700., 700., high + 700.))
                };
                let n = line(1, 1.).max(line(2, 1.7)) + 0.3 * group;
                let seen = |n: f32| reach((0.3 + 0.7 * n).clamp(0., 1.), *amount, *soft * 0.5);
                // Most places are far from a line, whatever the tear is.
                if seen(n + 0.25) <= 0. {
                    return 0.;
                }
                seen(n + 0.25 * tear(8, 9.))
            }
            Work::Combine([first, second], how) => match (first, second) {
                (Some(_), Some(_)) => {
                    let a = self.mask(*first);
                    match how {
                        0 if a <= 0. => 0.,
                        0 => a * self.mask(*second),
                        1 => a.max(self.mask(*second)),
                        _ if a <= 0. => 0.,
                        _ => a * (1. - self.mask(*second)),
                    }
                }
                (None, Some(_)) if *how == 2 => 1. - self.mask(*second),
                (one, other) => self.mask(one.or(*other)),
            },
            _ => 1.,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Mesh, Quality, mesh};
    use tree_grow::{Limits, grow};
    use tree_model::material::{Material, NodeId, PLACES, Step};
    use tree_model::properties::Holds;
    use tree_model::{Kind, Model, Value};

    /// A trunk of one piece with a branch, both in this material.
    fn wearing(material: Option<Material>, quality: Quality) -> Mesh {
        let mut model = Model::new("");
        let id = material.map(|m| model.add_material(m).unwrap());
        let trunk = model.add(Kind::Branch, "", model.root()).unwrap();
        let twig = model.add(Kind::Branch, "", trunk).unwrap();
        for (g, radius) in [(trunk, 0.3), (twig, 0.1)] {
            let g = model.generator_mut(g).unwrap();
            g.material = id;
            g.set_number("radius", radius);
            g.set_number("length", 3.);
        }
        let g = model.generator_mut(trunk).unwrap();
        g.set_choice("body", "sculpted");
        g.set_number("dirt", 0.);
        mesh(&model, &grow(&model, Limits::default()), quality)
    }
    fn set(m: &mut Material, id: NodeId, key: &str, value: f32) {
        m.node_mut(id).unwrap().set(key, Value::Number(value));
    }
    fn choose(m: &mut Material, id: NodeId, key: &str, name: &str) {
        m.node_mut(id).unwrap().set(key, Value::Text(name.into()));
    }
    /// All kinds of nodes, each of which can be seen.
    fn all() -> Material {
        let mut m = Material::new("");
        let first = m.nodes()[1].id;
        let mut add = |step| m.add(step).unwrap();
        let [second, plain] = [add(Step::Scan), add(Step::Plain)];
        let [blend, settle, adjust] = [Step::Blend, Step::Settle, Step::Adjust].map(&mut add);
        let [noise, cracks, marks, both] =
            [Step::Noise, Step::Place, Step::Marks, Step::Combine].map(&mut add);
        choose(&mut m, second, "scan", "pine");
        choose(&mut m, cracks, "where", "cracks");
        choose(&mut m, both, "how", "either");
        for n in [first, second] {
            set(&mut m, n, "tint", 0.5);
            set(&mut m, n, "even", 0.4);
        }
        set(&mut m, adjust, "light", 0.8);
        for (to, key, from) in [
            (blend, "first", first),
            (blend, "second", second),
            (blend, "mask", noise),
            (cracks, "layer", blend),
            (both, "first", cracks),
            (both, "second", marks),
            (settle, "on", blend),
            (settle, "top", plain),
            (settle, "mask", both),
            (adjust, "layer", settle),
            (m.output().id, "layer", adjust),
        ] {
            m.connect(to, key, Some(from)).unwrap();
        }
        m
    }

    /// A setting that does nothing is worse than none.
    #[test]
    fn every_setting_of_every_node_changes_the_bark() {
        let base = all();
        let before = wearing(Some(base.clone()), Quality::Low);
        std::thread::scope(|s| {
            for node in base.nodes() {
                let (base, before) = (&base, &before);
                s.spawn(move || {
                    for p in node.step.properties() {
                        let mut m = base.clone();
                        let value = match p.holds {
                            Holds::Number { range, .. } => {
                                let now = node.number(p.key);
                                let to = if now * 2. > range.1 {
                                    now * 0.4
                                } else {
                                    now * 2.
                                };
                                Value::Number(to)
                            }
                            Holds::Choice(names) => {
                                let other = names.iter().find(|n| **n != node.choice(p.key));
                                Value::Text((*other.unwrap()).into())
                            }
                            Holds::Color(_) => Value::Text("#20a040".into()),
                        };
                        m.node_mut(node.id).unwrap().set(p.key, value);
                        let name = node.step.name();
                        assert!(m != *base, "{} of {name}", p.key);
                        let after = wearing(Some(m), Quality::Low);
                        assert!(after != *before, "{} of {name}", p.key);
                    }
                });
            }
        });
    }

    #[test]
    fn trunk_and_branches_wear_the_same() {
        let bare = wearing(None, Quality::Low);
        assert!(bare.sections.iter().any(|s| s.texture.is_none()));
        let worn = wearing(Some(all()), Quality::Low);
        assert!(worn.sections.iter().all(|s| s.texture.is_some()));
        assert_eq!(worn.sections.len(), 2);
        let means: Vec<_> = (worn.sections.iter())
            .map(|s| s.texture.as_ref().unwrap().mean)
            .collect();
        for i in 0..3 {
            assert!(means[0][i].abs_diff(means[1][i]) < 25, "{means:?}");
        }
        assert_eq!(worn, wearing(Some(all()), Quality::Low), "the same again");
    }

    /// The own texture of a branch, and its colour if it has none.
    #[test]
    fn branches_can_show_their_own_texture() {
        let worn = |texture: &str, depth: f32, tint: f32| {
            let mut model = Model::new("");
            let mut m = Material::own("");
            let own = m.nodes()[1].id;
            set(&mut m, own, "depth", depth);
            set(&mut m, own, "tint", tint);
            let id = model.add_material(m).unwrap();
            let trunk = model.add(Kind::Branch, "", model.root()).unwrap();
            let g = model.generator_mut(trunk).unwrap();
            g.material = Some(id);
            g.set_choice("texture", texture);
            mesh(&model, &grow(&model, Limits::default()), Quality::Low)
        };
        assert!(worn("pine", 1., 0.) != worn("cherry", 1., 0.));
        assert!(worn("pine", 1., 0.) != worn("pine", 1., 0.5));
        assert!(worn("pine", 1., 0.) != worn("pine", 2., 0.));
        assert!(worn("plain", 1., 0.) != worn("plain", 4., 0.));
    }

    /// While someone puts a material together, most of it is not connected yet.
    #[test]
    fn unfinished_materials_are_painted_too() {
        for step in Step::ALL.into_iter().filter(|s| *s != Step::Output) {
            let mut m = Material::new("");
            let id = m.add(step).unwrap();
            let output = m.output().id;
            if m.connect(output, "layer", Some(id)).is_err() {
                // Masks are seen through a blend.
                let blend = m.add(Step::Blend).unwrap();
                let plain = m.add(Step::Plain).unwrap();
                let scan = m.nodes()[1].id;
                for (key, from) in [("first", scan), ("second", plain), ("mask", id)] {
                    m.connect(blend, key, Some(from)).unwrap();
                }
                m.connect(output, "layer", Some(blend)).unwrap();
            }
            assert!(wearing(Some(m), Quality::Low).triangles() > 0);
        }
        let mut m = Material::new("");
        let output = m.output().id;
        m.connect(output, "layer", None).unwrap();
        assert!(wearing(Some(m), Quality::Low).triangles() > 0);
    }

    #[test]
    fn amounts_go_from_nothing_to_everything() {
        for soft in [0., 0.3, 1.] {
            for v in [0., 0.4, 1.] {
                assert_eq!(super::reach(v, 0., soft), 0.);
                assert_eq!(super::reach(v, 1., soft), 1.);
            }
        }
        assert_eq!(PLACES.len(), 5, "`Place::cover` knows each by its number");
    }
}
