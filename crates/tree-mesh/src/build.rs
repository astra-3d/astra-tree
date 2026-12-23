use crate::atlas::{Shot, draw};
use crate::bark::Bark;
use crate::blob::BlobMaker;
use crate::blocks::{Stuff, Style, blocks};
use crate::canopy::CanopyMaker;
use crate::cap::CapMaker;
use crate::card::{Full, Look, Picture, billboards, frame};
use crate::collar::{Ground, Wears, collar};
use crate::fin::FinMaker;
use crate::foliage;
use crate::knot::KnotMaker;
use crate::leaf::{FrondMaker, LeafMaker};
use crate::own::OwnMaker;
use crate::paint::Paint;
use crate::sculpt::{Chart, Form, Layer, paint};
use crate::shell::ShellMaker;
use crate::skin::{Skin, sheet};
use crate::{Mesh, Quality, Section, Surface, shade};
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use tree_grow::chance::{child, salt, share};
use tree_grow::{Part, Plant, Quat, Shape, Vec3};
use tree_model::{Generator, Kind, Model};
use tree_texture::Photo;

/// Where a mesh stops growing: more than twenty times a tree for a game, in less than 800 MB.
pub const MAX_VERTICES: usize = 12_000_000;

/// How dark pictures of cards become inside, whatever the plant asks for.
const PICTURE_SHADE: f32 = 0.3;

/// Builds the surface of `plant`, which was grown from `model`.
pub fn mesh(model: &Model, plant: &Plant, quality: Quality) -> Mesh {
    let model = &*model.lived();
    let root = &model.generators()[0];
    let mut out = if quality == Quality::Billboard {
        billboard(model, plant)
    } else {
        finished(model, plant, quality, true)
    };
    shade::face(&mut out);
    shade::sway(&mut out, root.number("sway"));
    out
}

/// The surface with its shading, or the cubes that take its place.
fn finished(model: &Model, plant: &Plant, quality: Quality, with_cards: bool) -> Mesh {
    let root = &model.generators()[0];
    if root.choice("shading") != "blocks" {
        let mut out = build(model, plant, quality, with_cards);
        finish(&mut out, model);
        return out;
    }
    // From everything there is, so that a plant keeps its shape at every quality.
    let mut out = build(model, plant, Quality::High, false);
    if out.indices.is_empty() {
        return out;
    }
    let shade = root.number("ambient");
    shade::ambient(&mut out, shade);
    let larger = match quality {
        Quality::Cinematic => 0.5,
        Quality::High | Quality::Billboard => 1.,
        Quality::Medium => 1.5,
        Quality::Low => 2.5,
    };
    let style = Style {
        size: root.number("block") * larger,
        fullness: root.number("fullness"),
        ragged: root.number("ragged"),
        tones: root.number("block_tones"),
        shade,
        join: if quality == Quality::Cinematic { 1 } else { 16 },
        grain: root.choice("faces") == "worn",
    };
    let stuff: Vec<Stuff> = (model.generators().iter())
        .map(|g| match g.kind {
            Kind::Leaf | Kind::Frond | Kind::Blob | Kind::Canopy => Stuff::Leaves,
            Kind::Shell => Stuff::Moss,
            _ => Stuff::Wood,
        })
        .collect();
    let mut out = blocks(&out, &style, &stuff);
    out.bounds = bounds(&out);
    out
}

/// Shading that depends on the plant as a whole.
fn finish(out: &mut Mesh, model: &Model) {
    let root = &model.generators()[0];
    if root.choice("shading") == "faceted" {
        shade::facet(out);
    } else {
        let [low, high] = out.bounds.map(Vec3::from);
        // Below the middle, so that most of a crown is lit from above.
        let middle = low + (high - low) * Vec3::new(0.5, 0.4, 0.5);
        for i in 0..out.sections.len() {
            let section = &out.sections[i];
            let g = &model.generators()[section.generator as usize];
            let soft = if g.kind == Kind::Branch && section.surface == Surface::Card {
                softest(model, g)
            } else {
                g.number("soft")
            };
            shade::soften(out, middle, i, soft);
        }
    }
    shade::ambient(out, root.number("ambient"));
}

/// How soft the light is on what grows on a branch, which its picture shows.
fn softest(model: &Model, on: &Generator) -> f32 {
    let grown = model.generators().iter();
    let grown = grown.filter(|g| g.parent == Some(on.id) && g.id != on.id);
    grown.fold(0., |most, g| {
        most.max(g.number("soft")).max(softest(model, g))
    })
}

fn billboard(model: &Model, plant: &Plant) -> Mesh {
    let whole = finished(model, plant, Quality::Billboard, false);
    if whole.indices.is_empty() {
        return whole;
    }
    let front = Shot {
        mesh: whole,
        frame: [Vec3::X, Vec3::Y, Vec3::Z],
        origin: Vec3::ZERO,
    };
    let side = Shot {
        mesh: front.mesh.clone(),
        frame: [-Vec3::Z, Vec3::Y, Vec3::X],
        origin: Vec3::ZERO,
    };
    let shots = [front, side];
    let (atlas, cells) = draw(&shots, Quality::Billboard.atlas());
    let mut out = billboards(&shots, &cells);
    out.sections = vec![Section {
        generator: 0,
        surface: Surface::Card,
        texture: None,
        indices: 0..out.indices.len() as u32,
    }];
    out.atlas = Some(atlas);
    out.cut = shots[0].mesh.cut;
    out.bounds = bounds(&out);
    out
}

/// What makes the parts of one generator.
enum Maker {
    Bark(Bark, Vec<usize>),
    Leaf(LeafMaker),
    Frond(FrondMaker),
    Blob(BlobMaker),
    Canopy(CanopyMaker),
    Cap(CapMaker),
    Knot(KnotMaker),
    Shell(ShellMaker),
    Fin(FinMaker, Paint),
    Own(OwnMaker),
    /// Places are not seen.
    Nothing,
}
/// The bark that something sits on.
struct Under {
    /// The place of the branch in the plant.
    part: u32,
    skin: Skin,
    color: [u8; 4],
    /// It has a picture of bark.
    dressed: bool,
    /// How its picture lies on it, once that is asked for. Only sculpted ones have one.
    chart: OnceCell<Option<Chart>>,
}
/// Bark of a parent that runs up on its branches.
struct Joint {
    /// The place of the parent in the plant.
    on: u32,
    bark: Mesh,
}
/// Pictures of layered bark that the branches of a generator share, by its place in the model.
type Strips = BTreeMap<u32, (Photo, [f32; 3])>;

/// Paints the leaves that wear a material.
fn leaves(model: &Model, plant: &Plant, quality: Quality) -> Strips {
    let mut out = Strips::new();
    for parts in plant.parts.chunk_by(|a, b| a.generator == b.generator) {
        let index = parts[0].generator;
        let g = &model.generators()[index as usize];
        let material = g.material.filter(|_| g.kind == Kind::Leaf);
        if let (Some(m), false) = (
            material.and_then(|m| model.material(m)),
            out.contains_key(&index),
        ) && let Some(photo) = foliage::picture(g, m, quality)
        {
            out.insert(index, (photo, [1.; 3]));
        }
    }
    out
}

/// Paints bark for the generators that want it and whose branches are not all sculpted.
fn strips(
    model: &Model,
    plant: &Plant,
    owners: &[u32],
    leaves: Strips,
    quality: Quality,
) -> Strips {
    let generators = model.generators();
    let mut widest: BTreeMap<u32, f32> = BTreeMap::new();
    for (i, part) in plant.parts.iter().enumerate() {
        let Shape::Branch(branch) = part.shape else {
            continue;
        };
        let g = &generators[part.generator as usize];
        let shown = owners.get(i).is_none_or(|o| *o == NONE);
        if shown && g.kind == Kind::Branch && painted(g) && !sculpted(generators, plant, i) {
            let widest = widest.entry(part.generator).or_default();
            *widest = widest.max(branch.radius);
        }
    }
    let covers = |on: &Generator| -> Vec<&Generator> {
        let all = generators.iter();
        all.filter(|g| g.kind == Kind::Shell && g.parent == Some(on.id))
            .collect()
    };
    let alike = |a: &Generator, b: &Generator| {
        if a.material.is_some() || b.material.is_some() {
            return a.material == b.material
                && a.number("tiling") == b.number("tiling")
                && a.texture() == b.texture();
        }
        let numbers = ["tiling", "second_share", "relief", "tint"];
        numbers.iter().all(|k| a.number(k) == b.number(k))
            && a.choice("second") == b.choice("second")
            && a.color("color") == b.color("color")
            && a.texture() == b.texture()
    };
    let mut out = leaves;
    for (index, radius) in widest {
        let g = &generators[index as usize];
        // Branches with the bark of what they grow on share its picture as well.
        let on = generators.iter().position(|o| Some(o.id) == g.parent);
        let on = on.filter(|on| covers(g).is_empty() && alike(g, &generators[*on]));
        if let Some(same) = on.and_then(|on| out.get(&(on as u32)).cloned()) {
            out.insert(index, same);
            continue;
        }
        let layers: Vec<Layer> = (covers(g).into_iter())
            .map(|shell| {
                let key = child(salt("strip"), u64::from(shell.id.0));
                Layer {
                    shell: ShellMaker::new(shell, quality),
                    key,
                    range: [0., 1.],
                    color: Paint::new(shell).tint(key),
                    photo: shell.texture(),
                }
            })
            .collect();
        let key = child(salt("strip"), u64::from(g.id.0));
        let color = Paint::new(g).tint(key);
        let (photo, _) = paint(
            &Form::strip(key, radius),
            (g, g.material.and_then(|m| model.material(m))),
            &layers,
            color,
            quality,
        );
        let shade = [0, 1, 2].map(|i| f32::from(photo.mean[i]) / f32::from(color[i].max(1)));
        out.insert(index, (Photo::Own(photo.into()), shade));
    }
    out
}

struct Builder<'a> {
    model: &'a Model,
    generators: &'a [Generator],
    strips: &'a Strips,
    quality: Quality,
    /// What the part before sat on, as the next one often sits on it too.
    under: Option<Under>,
    generator: &'a Generator,
    paint: Paint,
    maker: Maker,
    /// Bare wood, which has no bark. It becomes a section of its own.
    wood: Mesh,
    /// The share of parts that stay, and how much larger that makes them.
    keep: (f32, f32),
    /// Sculpted trunks with their place in the plant. They have a picture each.
    bodies: Vec<(u32, Mesh, Photo)>,
    /// What belongs to the bark of parents.
    joints: Vec<Joint>,
    /// Where a picture is taken from. Leaves turn towards it, or many would be slivers in it.
    viewer: Option<Vec3>,
}
impl<'a> Builder<'a> {
    fn new(model: &'a Model, strips: &'a Strips, index: u32, quality: Quality) -> Self {
        let generators = model.generators();
        let g = &generators[index as usize];
        let shade = strips.get(&index).map(|s| s.1);
        let maker = match g.kind {
            Kind::Leaf => Maker::Leaf(LeafMaker::new(g, quality)),
            Kind::Frond => Maker::Frond(FrondMaker::new(g, quality)),
            Kind::Blob => Maker::Blob(BlobMaker::new(g, quality)),
            Kind::Canopy => Maker::Canopy(CanopyMaker::new(g, quality)),
            Kind::Cap => Maker::Cap(CapMaker::new(g, quality)),
            Kind::Knot => Maker::Knot(KnotMaker::new(g, quality)),
            Kind::Shell => Maker::Shell(ShellMaker::new(g, quality)),
            Kind::Fin => Maker::Fin(FinMaker::new(g, quality), Paint::of(g, "under")),
            Kind::Mesh => Maker::Own(OwnMaker::new(g, quality)),
            Kind::Branch | Kind::Vine => {
                Maker::Bark(Bark::new(g, quality).wearing(shade), Vec::new())
            }
            Kind::Tree | Kind::Zone | Kind::Reference => Maker::Nothing,
        };
        let share = if g.kind == Kind::Leaf {
            quality.leaves()
        } else {
            1.
        };
        Self {
            model,
            generators,
            strips,
            quality,
            under: None,
            generator: g,
            paint: match strips.get(&index) {
                Some((photo, _)) if g.kind == Kind::Leaf => Paint::worn(g, photo.mean),
                _ => Paint::new(g),
            },
            maker,
            wood: Mesh::default(),
            keep: (share, 1. / share.sqrt()),
            bodies: Vec::new(),
            joints: Vec::new(),
            viewer: None,
        }
    }
    fn keeps(&self, part: &Part) -> bool {
        share(part.key, salt("keep")) < self.keep.0
    }
    /// Finds the bark under a part.
    fn look_under(&mut self, plant: &Plant, part: &Part) {
        let Some(index) = part.parent else { return };
        if self.under.as_ref().is_some_and(|u| u.part == index) {
            return;
        }
        let on = &plant.parts[index as usize];
        let Shape::Branch(branch) = on.shape else {
            return;
        };
        let g = &self.generators[on.generator as usize];
        let shade = self.strips.get(&on.generator).map(|s| s.1);
        let bark = Bark::new(g, self.quality).wearing(shade);
        let mut skin = Skin::new(&bark, &branch, plant.spine(on));
        if sculpted(self.generators, plant, index as usize) {
            skin = skin.on(self.form(plant, index as usize, &branch));
        }
        self.under = Some(Under {
            part: index,
            skin,
            color: bark.color(&Paint::new(g), on.key),
            dressed: painted(g) || g.texture().is_some(),
            chart: OnceCell::new(),
        });
    }
    fn form(&self, plant: &Plant, index: usize, branch: &tree_grow::Branch) -> Form {
        form(self.generators, plant, index, branch, self.quality)
    }
    /// Makes a trunk of one piece from a branch and what lies on it.
    fn sculpt(&mut self, plant: &Plant, index: usize, branch: &tree_grow::Branch) {
        let part = &plant.parts[index];
        let form = self.form(plant, index, branch);
        let on = plant
            .parts
            .iter()
            .filter(|p| p.parent == Some(index as u32));
        let layers: Vec<Layer> = on
            .filter_map(|p| {
                let Shape::Shell(range) = p.shape else {
                    return None;
                };
                let g = &self.generators[p.generator as usize];
                Some(Layer {
                    shell: ShellMaker::new(g, self.quality),
                    key: p.key,
                    range,
                    color: Paint::new(g).tint(p.key),
                    photo: g.texture(),
                })
            })
            .collect();
        let color = self.paint.tint(part.key);
        let (photo, relief) = paint(
            &form,
            (
                self.generator,
                (self.generator.material).and_then(|m| self.model.material(m)),
            ),
            &layers,
            color,
            self.quality,
        );
        let mesh = form.mesh(self.quality, part.phase, photo.mean, &relief);
        self.bodies
            .push((index as u32, mesh, Photo::Own(photo.into())));
    }
    /// Cuts the hollows of a branch into its bark, or what covers that: the triangles from
    /// `start` on.
    fn open_hollows(&mut self, out: &mut Mesh, start: usize, plant: &Plant, index: usize) {
        let on = Some(self.generators[plant.parts[index].generator as usize].id);
        let knots = self.generators.iter().enumerate();
        let knots = knots.filter(|(_, g)| g.kind == Kind::Knot && g.parent == on);
        for (i, g) in knots {
            let maker = KnotMaker::new(g, self.quality);
            if !maker.opens() {
                continue;
            }
            let of = |p: &&Part| p.generator == i as u32 && p.parent == Some(index as u32);
            for part in plant.parts.iter().filter(of) {
                self.look_under(plant, part);
                if let (Shape::Knot(mark), Some(under)) = (&part.shape, &self.under) {
                    maker.open(out, start, (part, mark), &under.skin);
                }
            }
        }
    }
    /// Moves the bare wood of all parts so far behind what is there. Returns its triangles.
    fn add_wood(&mut self, out: &mut Mesh) -> std::ops::Range<u32> {
        let first = out.vertices.len() as u32;
        let start = out.indices.len() as u32;
        out.vertices.append(&mut self.wood.vertices);
        let wood = self.wood.indices.drain(..);
        out.indices.extend(wood.map(|i| first + i));
        start..out.indices.len() as u32
    }
    /// Adds a part. The end of an `open` branch is closed by another part.
    fn add(&mut self, out: &mut Mesh, plant: &Plant, index: usize, open: bool) {
        let part = &plant.parts[index];
        self.paint.stain = plant.stains.get(&(index as u32)).copied();
        if let (Shape::Branch(branch), true) = (part.shape, sculpted(self.generators, plant, index))
        {
            return self.sculpt(plant, index, &branch);
        }
        // What the trunk has in itself already.
        if matches!(self.generator.kind, Kind::Knot | Kind::Shell)
            && (part.parent).is_some_and(|on| sculpted(self.generators, plant, on as usize))
        {
            return;
        }
        // The same for branches with a picture that has it.
        if self.generator.kind == Kind::Shell
            && (part.parent)
                .is_some_and(|on| (self.strips).contains_key(&plant.parts[on as usize].generator))
        {
            return;
        }
        let keeps = self.keeps(part);
        let grows = self.generator.kind == Kind::Branch && self.quality > Quality::Low;
        if self.generator.kind.sits_on_bark() || grows {
            self.look_under(plant, part);
        }
        match (&mut self.maker, part.shape) {
            (Maker::Bark(bark, keep), Shape::Branch(branch)) => {
                let spine = plant.spine(part);
                bark.simplify(&branch, spine, keep);
                let parent = part.parent.map(|p| &plant.parts[p as usize]);
                // Vines lie on their parents and keep their own shading.
                let on = parent.filter(|_| self.generator.kind == Kind::Branch);
                let on = on.and_then(|p| plant.sample(p, part.place));
                let (mut rows, mut same) = (None, false);
                if let (true, Some(on), Some(under)) = (grows, on, &self.under)
                    && Some(under.part) == part.parent
                {
                    let own = Skin::new(bark, &branch, spine);
                    let place = part.place;
                    let chart = (under.chart).get_or_init(|| under.skin.chart(self.quality));
                    let ground = Ground {
                        skin: &under.skin,
                        on,
                        place,
                        chart: chart.as_ref(),
                        trunk: parent.is_some_and(|p| p.parent.is_none()),
                    };
                    same = parent.is_some_and(|p| {
                        let on = &self.generators[p.generator as usize];
                        let own = self.generator;
                        own.material == on.material && own.choice("texture") == on.choice("texture")
                    });
                    let wears = if same {
                        Wears::Branch(bark.color(&self.paint, part.key))
                    } else {
                        Wears::Parent(under.color)
                    };
                    let look = (0.7 * bark.blend, wears);
                    let own = (&own, bark.sides, branch.radius);
                    // Blocks show no seam, and would only be more.
                    if self.model.generators()[0].choice("shading") != "blocks" {
                        rows = collar(&ground, own, part, look, self.quality);
                    }
                }
                // One that has a collar needs no light of its parent.
                let on = on.filter(|_| rows.is_none());
                let foot = rows.take_if(|_| same);
                if let (Some(rows), Some(on)) = (rows, part.parent) {
                    if self.joints.last().is_none_or(|j| j.on != on) {
                        let bark = Mesh::default();
                        self.joints.push(Joint { on, bark });
                    }
                    if let Some(joint) = self.joints.last_mut() {
                        sheet(&mut joint.bark, &rows, true, |_, _| true);
                    }
                }
                let start = out.indices.len();
                bark.add(
                    (out, &mut self.wood),
                    &self.paint,
                    (part, &branch),
                    (spine, keep),
                    (on, open),
                );
                self.open_hollows(out, start, plant, index);
                if let Some(foot) = foot {
                    sheet(out, &foot, true, |_, _| true);
                }
            }
            (Maker::Leaf(maker), Shape::Leaf(mut leaf)) => {
                if let Some(viewer) = self.viewer {
                    /// How far leaves turn: 1 is flat like in a herbarium.
                    const TURN: f32 = 0.55;
                    let up = leaf.rotation * Vec3::Y;
                    let to = if up.dot(viewer) < 0. { -viewer } else { viewer };
                    let turned = up.lerp(to, TURN).normalize_or(up);
                    leaf.rotation = Quat::from_rotation_arc(up, turned) * leaf.rotation;
                }
                if keeps {
                    maker.add(out, &self.paint, part, &leaf, self.keep.1);
                }
            }
            (Maker::Frond(maker), Shape::Frond(frond)) => {
                maker.add(out, &self.paint, plant, (part, &frond), self.viewer);
            }
            (Maker::Blob(maker), Shape::Blob(blob)) => {
                maker.add(out, &self.paint, part, &blob);
            }
            (Maker::Canopy(maker), Shape::Canopy(canopy)) => {
                let from = (self.generators, plant);
                maker.add(out, from, &self.paint, (part, &canopy));
            }
            (Maker::Own(maker), Shape::Mesh(item)) => maker.add(out, &self.paint, part, &item),
            (Maker::Cap(maker), Shape::Cap) => {
                if let Some(under) = &self.under {
                    let wood = self.paint.tint(part.key);
                    maker.add(
                        (out, &mut self.wood),
                        part,
                        &under.skin,
                        (under.color, wood),
                    );
                }
            }
            (Maker::Knot(maker), Shape::Knot(mark)) => {
                if let Some(under) = &self.under {
                    let colors = (under.color, self.paint.tint(part.key));
                    let wood = (!under.dressed).then_some(&mut self.wood);
                    maker.add((out, wood), (part, &mark), &under.skin, colors);
                }
            }
            (Maker::Shell(maker), Shape::Shell(range)) => {
                if let (Some(under), Some(on)) = (&self.under, part.parent) {
                    let start = out.indices.len();
                    maker.add(out, part, range, &under.skin, self.paint.tint(part.key));
                    self.open_hollows(out, start, plant, on as usize);
                }
            }
            (Maker::Fin(maker, below), Shape::Fin(mark)) => {
                if let Some(under) = &self.under {
                    let colors = [self.paint.tint(part.key), below.tint(part.key)];
                    maker.add(out, (part, &mark), &under.skin, colors);
                }
            }
            _ => {}
        }
    }
}

/// Whether its bark is painted, and no picture that repeats as it is.
fn painted(g: &Generator) -> bool {
    Form::wanted(g) || g.material.is_some()
}

/// Whether a part is a trunk of one piece.
fn sculpted(generators: &[Generator], plant: &Plant, index: usize) -> bool {
    /// More of a kind would take much time and many pictures.
    const MOST: usize = 3;
    let part = &plant.parts[index];
    let g = &generators[part.generator as usize];
    let earlier = index.checked_sub(MOST).map(|i| plant.parts[i].generator);
    part.parent.is_none()
        && g.kind == Kind::Branch
        && Form::wanted(g)
        && earlier != Some(part.generator)
}

/// The form of a sculpted trunk, with its knots and where branches leave it.
fn form(
    generators: &[Generator],
    plant: &Plant,
    index: usize,
    branch: &tree_grow::Branch,
    quality: Quality,
) -> Form {
    let part = &plant.parts[index];
    let g = &generators[part.generator as usize];
    let mut form = Form::new(g, part.key, (branch, plant.spine(part)), quality);
    for on in plant
        .parts
        .iter()
        .filter(|p| p.parent == Some(index as u32))
    {
        if let Shape::Knot(mark) = &on.shape {
            let knot = &generators[on.generator as usize];
            form.add_knot(knot, on.key, on.place, mark);
        }
        if let (Shape::Branch(limb), Kind::Branch) =
            (&on.shape, generators[on.generator as usize].kind)
        {
            let spine = plant.spine(on);
            let way = spine[1].position - spine[0].position;
            form.add_limb(on.place, way.normalize_or(Vec3::Y), limb.radius);
        }
    }
    form
}

/// The place on the bark of a branch that is closest to `p`: along it from 0 to 1, and around
/// it in radians, as marks on it are given.
pub fn locate(
    model: &Model,
    plant: &Plant,
    index: usize,
    p: Vec3,
    quality: Quality,
) -> Option<(f32, f32)> {
    let part = plant.parts.get(index)?;
    let Shape::Branch(branch) = part.shape else {
        return None;
    };
    let g = &model.generators()[part.generator as usize];
    let spine = plant.spine(part);
    let mut skin = Skin::new(&Bark::new(g, quality), &branch, spine);
    if sculpted(model.generators(), plant, index) {
        skin = skin.on(form(model.generators(), plant, index, &branch, quality));
    }
    let gap = |i: &usize| spine[*i].position.distance_squared(p);
    let near = (0..spine.len()).min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
    let on = &spine[near];
    let off = on.rotation.conjugate() * (p - on.position);
    let last = (spine.len() - 1) as f32;
    let mut best = (near as f32 / last, libm::atan2f(off.y, off.x));
    let far = |(place, angle): (f32, f32)| skin.at(place, angle).position.distance_squared(p);
    let mut least = far(best);
    let (mut along, mut turn) = (1. / last, 0.4);
    // Each time a smaller step to all sides, for as long as that comes closer.
    for _ in 0..16 {
        for _ in 0..8 {
            let around = [(along, 0.), (-along, 0.), (0., turn), (0., -turn)];
            let tries = around.map(|by| ((best.0 + by.0).clamp(0., 1.), best.1 + by.1));
            let next = tries.map(|at| (far(at), at));
            let next = next.into_iter().min_by(|a, b| a.0.total_cmp(&b.0))?;
            if next.0 >= least {
                break;
            }
            (least, best) = next;
        }
        (along, turn) = (along * 0.5, turn * 0.5);
    }
    Some((best.0, libm::remainderf(best.1, std::f32::consts::TAU)))
}

/// What parts are made of when they are no cards.
fn surface(g: &Generator) -> Surface {
    match g.kind {
        Kind::Branch | Kind::Vine | Kind::Cap | Kind::Knot => Surface::Bark,
        Kind::Canopy | Kind::Shell | Kind::Fin => Surface::Solid,
        // Photos of leaves are cut out where they are transparent.
        Kind::Leaf if g.texture().is_some() => Surface::Card,
        Kind::Mesh if g.choice("surface") == "solid" => Surface::Solid,
        _ => Surface::Leaf,
    }
}

/// The texture of a generator. What swells out of bark has that of the bark.
fn texture(generators: &[Generator], strips: &Strips, g: &Generator) -> Option<Photo> {
    let on = match g.kind {
        Kind::Cap | Kind::Knot => g.parent?,
        _ => g.id,
    };
    let index = generators.iter().position(|p| p.id == on)?;
    match strips.get(&(index as u32)) {
        Some((photo, _)) => Some(photo.clone()),
        None => generators[index].texture(),
    }
}

/// The branches whose ends have a cap.
fn capped(plant: &Plant) -> BTreeSet<u32> {
    let caps = plant.parts.iter().filter(|p| p.shape == Shape::Cap);
    caps.filter_map(|p| p.parent).collect()
}

/// How the parts of a generator become cards, if they do.
#[derive(Clone, Copy)]
struct Cards {
    pictures: usize,
    /// None is one that turns to the viewer.
    planes: usize,
    /// How far both halves bend down.
    fold: f32,
    /// Rows along it, which let it bend that way as well.
    rows: usize,
}
impl Cards {
    fn of(g: &Generator, quality: Quality) -> Option<Self> {
        match g.kind {
            Kind::Branch => {
                let cards = g.choice("cards");
                let from = match cards {
                    "always" => Quality::Cinematic,
                    "games" => Quality::High,
                    "far" => Quality::Medium,
                    _ => return None,
                };
                (quality <= from).then(|| Self {
                    pictures: g.number("pictures") as usize,
                    planes: if g.choice("faces") == "viewer" {
                        0
                    } else if quality <= Quality::Low {
                        // From afar nobody sees that they do not cross.
                        1
                    } else {
                        g.number("planes") as usize
                    },
                    fold: if quality >= Quality::Medium {
                        g.number("card_fold").to_radians()
                    } else {
                        0.
                    },
                    rows: match quality {
                        Quality::High | Quality::Cinematic => 2,
                        Quality::Medium => 1,
                        Quality::Low | Quality::Billboard => 0,
                    },
                })
            }
            Kind::Leaf => match g.choice("style") {
                "card" => Some(1),
                "crossed" => Some(2),
                "facing" => Some(0),
                _ => None,
            }
            .map(|planes| Self {
                pictures: 1,
                planes,
                fold: 0.,
                rows: 0,
            }),
            _ => None,
        }
    }
}

/// No part.
const NONE: u32 = u32::MAX;

fn build(model: &Model, plant: &Plant, quality: Quality, with_cards: bool) -> Mesh {
    let generators = model.generators();
    let cards: Vec<Option<Cards>> = (generators.iter())
        .map(|g| Cards::of(g, quality).filter(|_| with_cards))
        .collect();
    // The part whose picture shows a part: itself or something it grows on.
    let mut owners = vec![NONE; if with_cards { plant.parts.len() } else { 0 }];
    let mut members: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (i, part) in plant.parts.iter().enumerate().take(owners.len()) {
        let above = part.parent.map_or(NONE, |p| owners[p as usize]);
        owners[i] = if above != NONE {
            above
        } else if cards[part.generator as usize].is_some() {
            members.entry(part.generator).or_default().push(i as u32);
            i as u32
        } else {
            NONE
        };
    }
    let open = capped(plant);
    let looks = looks(generators, plant, &owners);
    let leaves = leaves(model, plant, quality);
    // Pictures show leaves as they are up close.
    let near = (quality < Quality::High).then(|| self::leaves(model, plant, Quality::High));
    let (atlas, pictures) = photograph(
        (model, near.as_ref().unwrap_or(&leaves)),
        plant,
        (&owners, &open),
        (&members, &looks),
        &cards,
        quality,
    );

    let strips = strips(model, plant, &owners, leaves, quality);
    let mut out = Mesh {
        atlas,
        ..Mesh::default()
    };
    // References repeat generators, so the parts of one can be in several places.
    let mut runs: BTreeMap<u32, Vec<std::ops::Range<usize>>> = BTreeMap::new();
    let mut at = 0;
    for parts in plant.parts.chunk_by(|a, b| a.generator == b.generator) {
        let run = at..at + parts.len();
        at = run.end;
        runs.entry(parts[0].generator).or_default().push(run);
    }
    let mut joints = Vec::new();
    // The sections of sculpted trunks, by their place in the plant.
    let mut bodies: BTreeMap<u32, usize> = BTreeMap::new();
    for (index, runs) in runs {
        let generator = &generators[index as usize];
        let mut builder = Builder::new(model, &strips, index, quality);
        let pictures = pictures.get(&index);
        let start = out.indices.len() as u32;
        for i in runs.into_iter().flatten() {
            let part = &plant.parts[i];
            let owner = owners.get(i).copied().unwrap_or(NONE);
            if out.vertices.len() > MAX_VERTICES {
                out.cut = true;
                break;
            }
            if owner == NONE {
                builder.add(&mut out, plant, i, open.contains(&(i as u32)));
            } else if let (true, Some(pictures), Some(card)) =
                (owner as usize == i, pictures, cards[index as usize])
            {
                if !builder.keeps(part) {
                    continue;
                }
                let look = looks.get(&(i as u32)).copied().unwrap_or_default();
                let (from, many) = like(pictures, look);
                let pick = (share(part.key, salt("picture")) * many as f32) as usize;
                builder.paint.stain = plant.stains.get(&(i as u32)).copied();
                let flutter = match generator.kind {
                    Kind::Leaf => generator.number("flutter"),
                    // Of the leaves in the picture, which are small beside it.
                    _ => 0.02,
                };
                let how = (card.planes, (card.fold, card.rows), builder.keep.1, flutter);
                pictures[from + pick].add(&mut out, &builder.paint, plant, part, how);
            }
        }
        let indices = start..out.indices.len() as u32;
        if !indices.is_empty() {
            out.sections.push(Section {
                generator: index,
                surface: if pictures.is_some() {
                    Surface::Card
                } else {
                    surface(generator)
                },
                texture: if pictures.is_some() {
                    None
                } else {
                    texture(generators, &strips, generator)
                },
                indices,
            });
        }
        let indices = builder.add_wood(&mut out);
        if !indices.is_empty() {
            out.sections.push(Section {
                generator: index,
                surface: Surface::Solid,
                texture: tree_texture::find("weathered"),
                indices,
            });
        }
        joints.append(&mut builder.joints);
        for (part, body, photo) in builder.bodies {
            bodies.insert(part, out.sections.len());
            let first = out.vertices.len() as u32;
            let start = out.indices.len() as u32;
            out.vertices.extend(body.vertices);
            out.indices.extend(body.indices.iter().map(|i| first + i));
            out.sections.push(Section {
                generator: index,
                surface: Surface::Bark,
                texture: Some(photo),
                indices: start..out.indices.len() as u32,
            });
        }
    }
    join(&mut out, plant, joints, &bodies);
    out.bounds = bounds(&out);
    out
}

/// Adds bark that runs up on branches to the sections of the parents.
fn join(out: &mut Mesh, plant: &Plant, joints: Vec<Joint>, bodies: &BTreeMap<u32, usize>) {
    let mut more: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    for mut joint in joints {
        let body = bodies.get(&joint.on).copied();
        let of = plant.parts[joint.on as usize].generator;
        let section = body.or_else(|| {
            let bark = |s: &Section| s.generator == of && s.surface == Surface::Bark;
            out.sections.iter().position(bark)
        });
        let Some(section) = section else { continue };
        if body.is_some() {
            // A body has the mean colour of its picture.
            let at = out.sections[section].indices.start as usize;
            let color = out.vertices[out.indices[at] as usize].color;
            joint.bark.vertices.iter_mut().for_each(|v| v.color = color);
        }
        let first = out.vertices.len() as u32;
        out.vertices.append(&mut joint.bark.vertices);
        let own = more.entry(section).or_default();
        own.extend(joint.bark.indices.iter().map(|i| first + i));
    }
    // From the last one on, so that places before it stay.
    for (section, own) in more.into_iter().rev() {
        let end = out.sections[section].indices.end;
        let count = own.len() as u32;
        out.indices.splice(end as usize..end as usize, own);
        out.sections[section].indices.end += count;
        for later in &mut out.sections[section + 1..] {
            later.indices.start += count;
            later.indices.end += count;
        }
    }
}

/// The pictures for a look, or for the one most like it: the first of them, and how many.
fn like(pictures: &[Picture], look: Look) -> (usize, usize) {
    let of = |look| {
        let first = pictures.iter().position(|p| p.look == look)?;
        Some((first, pictures.iter().filter(|p| p.look == look).count()))
    };
    of(look)
        .or_else(|| of(Look::Plain))
        .unwrap_or((0, pictures.len()))
}

/// How cards look that the brush changed: their colour, and how many leaves they have. All
/// others are plain.
fn looks(generators: &[Generator], plant: &Plant, owners: &[u32]) -> BTreeMap<u32, Look> {
    /// Kinds of branches for each generator, as every one takes room from the others.
    const MOST: usize = 5;
    #[derive(Default)]
    struct Leaves {
        /// The sum of their colours, and of how much those cover.
        sum: [f32; 4],
        count: usize,
        /// How many the brush added.
        more: i32,
    }
    let mut out = BTreeMap::new();
    if plant.stains.is_empty() && plant.changed.is_empty() || owners.is_empty() {
        return out;
    }
    let mut on: BTreeMap<u32, Leaves> = BTreeMap::new();
    for (i, owner) in owners.iter().enumerate().filter(|(_, o)| **o != NONE) {
        let stain = plant.stains.get(&(i as u32));
        if let Some(more) = plant.changed.get(&(i as u32)) {
            on.entry(*owner).or_default().more += more;
        }
        if *owner as usize == i {
            let kind = generators[plant.parts[i].generator as usize].kind;
            if kind == Kind::Leaf && stain.is_some() {
                out.insert(i as u32, Look::Neutral);
            }
        } else if !matches!(plant.parts[i].shape, Shape::Branch(_)) {
            let leaves = on.entry(*owner).or_default();
            leaves.count += 1;
            if let Some([r, g, b, cover]) = stain.map(|s| s.map(f32::from)) {
                let much = cover / 255.;
                let new = [r * much, g * much, b * much, much];
                (0..4).for_each(|i| leaves.sum[i] += new[i]);
            }
        }
    }
    let mut alike: BTreeMap<(u32, Look), Vec<u32>> = BTreeMap::new();
    for (owner, Leaves { sum, count, more }) in on {
        let before = (count as f32 - more as f32).max(1.);
        let full = match count as f32 / before {
            _ if more == 0 => Full::AsGrown,
            f if f < 0.15 => Full::Bare,
            f if f < 0.7 => Full::Sparse,
            f if f < 1.4 => Full::AsGrown,
            _ => Full::Dense,
        };
        let much = (sum[3] / count.max(1) as f32 * 2.).round() as u8;
        if much > 0 || full != Full::AsGrown {
            // Colours that nobody could tell apart from afar are one, and none if they are not
            // seen.
            let color = [0, 1, 2].map(|i| match much {
                0 => 0,
                _ => (sum[i] / sum[3] / 36.).round() as u8,
            });
            let of = plant.parts[owner as usize].generator;
            let look = Look::Brushed(full, much, color);
            alike.entry((of, look)).or_default().push(owner);
        }
    }
    let ids: BTreeSet<u32> = alike.keys().map(|k| k.0).collect();
    for of in ids {
        let mut looks: Vec<_> = alike.iter().filter(|(k, _)| k.0 == of).collect();
        looks.sort_by_key(|(k, parts)| (std::cmp::Reverse(parts.len()), k.1));
        let apart = |a: Look, b: Look| match (a, b) {
            (Look::Brushed(f, m, c), Look::Brushed(g, n, d)) => {
                let colors: u32 = (0..3).map(|i| u32::from(c[i].abs_diff(d[i])).pow(2)).sum();
                // Leaves where there should be none are seen first.
                let full = (f as u32).abs_diff(g as u32).pow(2) * 12;
                let colors = if m == 0 || n == 0 { 0 } else { colors };
                full + colors + u32::from(m.abs_diff(n)) * 6
            }
            _ => u32::MAX,
        };
        for (i, ((_, look), parts)) in looks.iter().enumerate() {
            let kept = looks[..looks.len().min(MOST)].iter().map(|(k, _)| k.1);
            let look = if i < MOST {
                *look
            } else {
                kept.min_by_key(|k| apart(*k, *look)).unwrap_or(*look)
            };
            out.extend(parts.iter().map(|p| (*p, look)));
        }
    }
    out
}

/// Draws the pictures of all generators that become cards.
fn photograph(
    (model, plain): (&Model, &Strips),
    plant: &Plant,
    (owners, open): (&[u32], &BTreeSet<u32>),
    (members, looks): (&BTreeMap<u32, Vec<u32>>, &BTreeMap<u32, Look>),
    cards: &[Option<Cards>],
    quality: Quality,
) -> (Option<crate::Atlas>, BTreeMap<u32, Vec<Picture>>) {
    // Evenly from all parts, as those at the top and at the bottom differ.
    let mut shots: BTreeMap<u32, Shot> = BTreeMap::new();
    let mut warmth: BTreeMap<u32, f32> = BTreeMap::new();
    let mut shown: BTreeMap<u32, Look> = BTreeMap::new();
    for (generator, all) in members {
        let wanted = cards[*generator as usize].map_or(1, |c| c.pictures);
        let mut alike: BTreeMap<Look, Vec<u32>> = BTreeMap::new();
        for part in all {
            let look = looks.get(part).copied().unwrap_or_default();
            alike.entry(look).or_default().push(*part);
        }
        let mut chosen = Vec::new();
        for (look, parts) in &alike {
            // One of each colour is enough beside the others.
            let wanted = if *look == Look::Plain { wanted } else { 1 };
            let count = wanted.min(parts.len());
            chosen.extend((0..count).map(|i| {
                let part = parts[(2 * i + 1) * parts.len() / (2 * count)];
                (part, *look, (2 * i + 1) as f32 / count as f32 - 1.)
            }));
        }
        for (part, look, warm) in chosen {
            warmth.insert(part, warm);
            shown.insert(part, look);
            let (origin, frame) = frame(plant, &plant.parts[part as usize]);
            let mesh = Mesh::default();
            shots.insert(
                part,
                Shot {
                    mesh,
                    frame,
                    origin,
                },
            );
        }
    }
    if shots.is_empty() {
        return (None, BTreeMap::new());
    }
    // Pictures show everything, whatever the quality is.
    let fine = if quality == Quality::Cinematic {
        quality
    } else {
        Quality::High
    };
    let mut builder: Option<(u32, Builder<'_>)> = None;
    for (i, (part, owner)) in plant.parts.iter().zip(owners).enumerate() {
        let Some(shot) = shots.get_mut(owner) else {
            continue;
        };
        let index = part.generator;
        if builder.as_ref().is_none_or(|b| b.0 != index) {
            builder = Some((index, Builder::new(model, plain, index, fine)));
        }
        let Some((_, builder)) = &mut builder else {
            continue;
        };
        let start = shot.mesh.indices.len() as u32;
        builder.viewer = Some(shot.frame[2]);
        // Leaves that have a picture each stand for all others.
        if builder.generator.kind == Kind::Leaf
            && let Some(warm) = warmth.get(&(i as u32))
        {
            match shown.get(&(i as u32)) {
                Some(Look::Neutral) => builder.paint.neutral(),
                _ => builder.paint.typical(*warm),
            }
        }
        builder.add(&mut shot.mesh, plant, i, open.contains(&(i as u32)));
        // Too small to be seen in a picture.
        builder.joints.clear();
        let surface = surface(builder.generator);
        let texture = texture(model.generators(), plain, builder.generator);
        let end = shot.mesh.indices.len() as u32;
        match shot.mesh.sections.last_mut() {
            Some(last)
                if (last.generator, last.surface) == (index, surface)
                    && last.texture == texture =>
            {
                last.indices.end = end;
            }
            _ => shot.mesh.sections.push(Section {
                generator: index,
                surface,
                texture,
                indices: start..end,
            }),
        }
        let indices = builder.add_wood(&mut shot.mesh);
        if !indices.is_empty() {
            shot.mesh.sections.push(Section {
                generator: index,
                surface: Surface::Solid,
                texture: None,
                indices,
            });
        }
    }
    for shot in shots.values_mut() {
        shot.mesh.bounds = bounds(&shot.mesh);
        shade::ambient(&mut shot.mesh, PICTURE_SHADE);
    }
    let (parts, shots): (Vec<u32>, Vec<Shot>) = shots.into_iter().unzip();
    let (atlas, cells) = draw(&shots, quality.atlas());
    let mut pictures: BTreeMap<u32, Vec<Picture>> = BTreeMap::new();
    for ((part, shot), cell) in parts.iter().zip(&shots).zip(cells) {
        let look = shown[part];
        let part = &plant.parts[*part as usize];
        pictures
            .entry(part.generator)
            .or_default()
            .push(Picture::new(shot, plant, part, cell, look));
    }
    for of in pictures.values_mut() {
        of.sort_by_key(|p| p.look);
    }
    (Some(atlas), pictures)
}

fn bounds(mesh: &Mesh) -> [[f32; 3]; 2] {
    let Some(first) = mesh.vertices.first() else {
        return [[0.; 3]; 2];
    };
    let first = Vec3::from(first.position);
    let [low, high] = mesh.vertices.iter().fold([first; 2], |[low, high], v| {
        let p = Vec3::from(v.position);
        [low.min(p), high.max(p)]
    });
    [low.to_array(), high.to_array()]
}

#[cfg(test)]
mod tests {
    /// What games can afford, and a tree for films from the same model.
    #[test]
    fn large_trees_fit_into_a_game_and_a_film() {
        for name in ["Oak", "Sakura", "Pine"] {
            let example = EXAMPLES.iter().find(|e| e.name == name);
            let model = (example.unwrap().model)();
            let plant = grow(&model, Limits::default());
            let count = |quality| super::finished(&model, &plant, quality, true).triangles();
            let high = count(Quality::High);
            assert!((20_000..40_000).contains(&high), "{name}: {high}");
            assert!(count(Quality::Medium) < 20_000, "{name}");
            assert!(count(Quality::Low) < 10_000, "{name}");
            // Every leaf is there, and the oak has the bark in its mesh as well.
            let least = if name == "Oak" { 2_000_000 } else { 500_000 };
            assert!(count(Quality::Cinematic) > least, "{name}");
        }
    }

    /// The bark of a trunk goes on in its own picture where it runs up on a branch.
    #[test]
    fn collars_start_without_a_seam() {
        let example = EXAMPLES.iter().find(|e| e.name == "Pine");
        let model = (example.unwrap().model)();
        let plant = grow(&model, Limits::default());
        let mesh = mesh(&model, &plant, Quality::High);
        let trunk = &mesh.sections[0];
        assert_eq!(trunk.generator, 1);
        let phase = plant.parts[0].phase;
        let triangles = mesh.indices[trunk.range()].as_chunks::<3>().0;
        let corner = |i: &u32| &mesh.vertices[*i as usize];
        let (body, collars): (Vec<&[u32; 3]>, Vec<&[u32; 3]>) = triangles
            .iter()
            .partition(|t| corner(&t[0]).wind[3] == phase);
        assert!(collars.len() > 100, "{}", collars.len());
        // Where one of its corners is just under the bark, both show the same place.
        let mut found = 0;
        for v in collars.iter().copied().flatten().map(corner) {
            let p = Vec3::from(v.position);
            for t in &body {
                let [a, b, c] = [0, 1, 2].map(|i| corner(&t[i]));
                let [x, y, z] = [a, b, c].map(|v| Vec3::from(v.position));
                let n = (y - x).cross(z - x);
                let size = n.length();
                if size < 1e-9 || (p - x).dot(n / size).abs() > 0.01 {
                    continue;
                }
                let part = |q: Vec3, r: Vec3| (r - q).cross(p - q).dot(n) / (size * size);
                let share = [part(y, z), part(z, x), part(x, y)];
                if share.iter().any(|s| *s < 0.) {
                    continue;
                }
                found += 1;
                for i in 0..2 {
                    let on = a.uv[i] * share[0] + b.uv[i] * share[1] + c.uv[i] * share[2];
                    let off = v.uv[i] - on;
                    // Around the trunk it may be a whole turn further.
                    let off = if i == 0 { off - off.round() } else { off };
                    assert!(off.abs() < 0.02, "{i}: {off}");
                }
            }
        }
        assert!(found > 100, "{found}");
    }

    /// A branch widens on a trunk with the same bark, in its own picture. Where that starts, it
    /// shows what the branch shows there.
    #[test]
    fn branches_widen_without_a_seam() {
        let example = EXAMPLES.iter().find(|e| e.name == "Pine");
        let model = (example.unwrap().model)();
        let plant = grow(&model, Limits::default());
        let mesh = mesh(&model, &plant, Quality::High);
        let limbs = mesh.sections.iter().find(|s| s.generator == 4).unwrap();
        let triangles = mesh.indices[limbs.range()].as_chunks::<3>().0;
        let corner = |i: u32| &mesh.vertices[i as usize];
        // The corners of a foot belong to triangles that run out.
        let runs_out = |t: &&[u32; 3]| t.iter().any(|i| corner(*i).wind[2] < 0.);
        assert!(triangles.iter().filter(runs_out).count() > 200);
        let share = |v: &crate::Vertex, t: &[u32; 3]| {
            let [a, b, c] = t.map(|i| Vec3::from(corner(i).position));
            let p = Vec3::from(v.position);
            let n = (b - a).cross(c - a);
            let size = n.length();
            let near = size > 1e-9 && (p - a).dot(n / size).abs() < 0.003;
            let part = |q: Vec3, r: Vec3| (r - q).cross(p - q).dot(n) / (size * size);
            let parts = [part(b, c), part(c, a), part(a, b)];
            (near && parts.iter().all(|s| *s >= 0.)).then_some(parts)
        };
        let mut found = 0;
        for (i, part) in plant.parts.iter().enumerate() {
            if part.generator != 4 || part.parent != Some(0) {
                continue;
            }
            let own = |t: &&[u32; 3]| corner(t[0]).wind[3] == part.phase;
            let own: Vec<_> = triangles.iter().filter(own).collect();
            // The foot comes after the rest of its branch.
            let Some(first) = own.iter().position(runs_out) else {
                continue;
            };
            let (branch, foot) = own.split_at(first);
            // Its last row is on the branch.
            let last = foot.iter().flat_map(|t| t.iter()).max().unwrap();
            let v = corner(*last);
            for t in branch {
                let Some(parts) = share(v, t) else { continue };
                found += 1;
                for (k, own) in v.uv.iter().enumerate() {
                    let on: f32 = (0..3).map(|j| parts[j] * corner(t[j]).uv[k]).sum();
                    let off = own - on;
                    let off = if k == 0 { off - off.round() } else { off };
                    assert!(off.abs() < 0.02, "{i} {k}: {off}");
                }
            }
        }
        assert!(found > 5, "{found}");
    }

    /// Bark of a slender trunk would be blurred in a square picture.
    #[test]
    fn slender_trunks_have_slender_pictures() {
        for (name, times) in [("Pine", 4), ("Oak", 1)] {
            let example = EXAMPLES.iter().find(|e| e.name == name);
            let model = (example.unwrap().model)();
            let plant = grow(&model, Limits::default());
            let mesh = mesh(&model, &plant, Quality::Low);
            let trunk = mesh.sections.iter().find_map(|s| s.texture.as_ref());
            let trunk = trunk.expect("the trunk comes first");
            let side = trunk.side();
            for pixels in [trunk.color_pixels(), trunk.normal_pixels()] {
                assert_eq!(pixels.len(), side * side * times, "{name}");
            }
            let same = trunk.surface_pixels().map(|p| p.len());
            assert_eq!(same, Some(side * side * times), "{name}");
        }
    }

    use super::*;
    use std::collections::HashMap;
    use tree_grow::{Limits, grow};
    use tree_model::examples::{EXAMPLES, Group};
    use tree_model::properties::{Holds, OF_THE_SURFACE, properties};
    use tree_model::{Curve, Setting, Value};

    fn trunk(change: impl FnOnce(&mut Generator)) -> (Model, Plant) {
        let mut m = Model::new("Test");
        let id = m.add(Kind::Branch, "Trunk", m.root()).unwrap();
        change(m.generator_mut(id).unwrap());
        let plant = grow(&m, Limits::default());
        (m, plant)
    }
    fn corners(mesh: &Mesh, triangle: &[u32]) -> [Vec3; 3] {
        std::array::from_fn(|i| Vec3::from(mesh.vertices[triangle[i] as usize].position))
    }

    #[test]
    fn examples_are_sound_at_every_quality() {
        let check = |example: &tree_model::examples::Example| {
            let model = (example.model)();
            let plant = grow(&model, Limits::default());
            let (mut last, mut pictures) = (0, None);
            for quality in Quality::ALL {
                let m = mesh(&model, &plant, quality);
                let count = m.triangles();
                assert!(count > last, "{} {quality:?}", example.name);
                // What a plant may cost in a game, up close.
                let is_game = quality == Quality::High;
                let hero = ["Oak", "Sakura", "Pine"].contains(&example.name);
                let budget = match example.group {
                    Group::Trees | Group::Conifers if hero => 40_000,
                    Group::Trees | Group::Conifers => 22_000,
                    Group::Exotic | Group::Stylized => 20_000,
                    Group::Bushes => 2_500,
                    Group::Grasses => 1_000,
                    Group::Flowers => 6_000,
                };
                assert!(!is_game || count < budget, "{}: {count}", example.name);
                // One step down, the pictures are still the same.
                if quality == Quality::Medium {
                    pictures = m.atlas.clone();
                }
                let far_only = (model.generators().iter())
                    .any(|g| g.kind == Kind::Branch && g.choice("cards") == "far");
                if is_game && !far_only && !hero {
                    assert!(m.atlas == pictures, "{}: other pictures", example.name);
                }
                last = m.triangles();
                assert!(!m.cut);
                let cards =
                    (m.sections.iter()).any(|s| s.surface == Surface::Card && s.texture.is_none());
                assert_eq!(cards, m.atlas.is_some());
                for s in m.sections.iter().filter(|s| s.surface.is_thin()) {
                    for t in m.indices[s.range()].as_chunks::<3>().0 {
                        let normal: Vec3 = (t.iter())
                            .map(|&i| Vec3::from(m.vertices[i as usize].normal))
                            .sum();
                        let [a, b, c] = corners(&m, t);
                        let (one, two) = (b - a, c - a);
                        let share = one.cross(two).dot(normal);
                        let least = -1e-3 * one.length() * two.length();
                        assert!(share >= least, "{} {quality:?}", example.name);
                    }
                }
                assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
                assert_eq!(m.sections.first().unwrap().indices.start, 0);
                assert_eq!(
                    m.sections.last().unwrap().indices.end as usize,
                    m.indices.len()
                );
                assert!(
                    m.sections
                        .windows(2)
                        .all(|s| s[0].indices.end == s[1].indices.start)
                );
                for v in &m.vertices {
                    let n = Vec3::from(v.normal);
                    assert!((n.length() - 1.).abs() < 1e-3 && Vec3::from(v.position).is_finite());
                }
            }
        };
        // Whoever is done takes the next one, as some take far longer than others.
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    while let Some(e) =
                        EXAMPLES.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                    {
                        check(e);
                    }
                });
            }
        });
    }

    /// Triangles face the same way as their normals.
    #[test]
    fn surfaces_face_outwards() {
        let (model, plant) = trunk(|g| {
            g.set_number("gnarl", 60.);
            g.set_number("radius", 0.2);
        });
        let m = mesh(&model, &plant, Quality::High);
        for t in m.indices.chunks(3) {
            let [a, b, c] = corners(&m, t);
            let face = (b - a).cross(c - a);
            let normal: Vec3 = t
                .iter()
                .map(|&i| Vec3::from(m.vertices[i as usize].normal))
                .sum();
            assert!(face.dot(normal) > 0.);
        }
    }

    /// Every edge has a triangle on both sides, but for the open base inside the parent.
    #[test]
    fn bark_is_closed() {
        let (model, plant) = trunk(|_| {});
        let m = mesh(&model, &plant, Quality::High);
        let place = |i: u32| m.vertices[i as usize].position.map(f32::to_bits);
        let mut edges = HashMap::new();
        for t in m.indices.chunks(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((place(a), place(b))).or_insert(0) += 1;
            }
        }
        let open = edges
            .keys()
            .filter(|(a, b)| !edges.contains_key(&(*b, *a)))
            .count();
        assert_eq!(open, 8, "only the ring at the base");
    }

    /// A trunk with some of everything on it.
    fn zoo() -> Model {
        let mut m = Model::new("Zoo");
        let trunk = m.add(Kind::Branch, "Trunk", m.root()).unwrap();
        m.generator_mut(trunk).unwrap().set_number("radius", 0.2);
        let twig = m.add(Kind::Branch, "Twigs", trunk).unwrap();
        m.generator_mut(twig).unwrap().set_number("count", 6.);
        for (kind, on) in [
            (Kind::Vine, trunk),
            (Kind::Frond, twig),
            (Kind::Leaf, twig),
            (Kind::Blob, twig),
            (Kind::Canopy, trunk),
            (Kind::Cap, trunk),
            (Kind::Knot, trunk),
            (Kind::Shell, trunk),
            (Kind::Fin, trunk),
            (Kind::Mesh, twig),
        ] {
            let id = m.add(kind, "", on).unwrap();
            m.generator_mut(id).unwrap().set_number("count", 5.);
            m.generator_mut(id).unwrap().set_choice("ends", "all");
        }
        m
    }

    /// The settings that growing leaves to the mesh do something here.
    #[test]
    fn every_setting_of_the_surface_changes_it() {
        const NEEDS: [(&str, &str, f32); 1] = [("across", "curl_in", 90.)];
        let base = zoo();
        for id in base.generators().iter().map(|g| g.id) {
            let kind = base.generator(id).unwrap().kind;
            let of_mesh =
                |key| OF_THE_SURFACE.contains(&key) || kind == Kind::Frond && key == "fold";
            for p in properties(kind).filter(|p| of_mesh(p.key)) {
                // The ground is no bark to blend with, and one trunk needs one picture.
                if ["blend", "pictures"].contains(&p.key)
                    && base.generator(id).unwrap().parent == Some(base.root())
                {
                    continue;
                }
                // Only what grows from the ground is sculpted.
                let body =
                    p.key == "body" || p.only.is_some_and(|o| ["body", "second"].contains(&o.0));
                if body && base.generator(id).unwrap().parent != Some(base.root()) {
                    continue;
                }
                let mut m = base.clone();
                let g = m.generator_mut(id).unwrap();
                if let Some((key, choices)) = p.only {
                    if key == "second" {
                        g.set_choice("body", "sculpted");
                    }
                    if body {
                        // Plain bark has no depth.
                        g.set_choice("texture", "craggy");
                    }
                    g.set_choice(key, choices[choices.len() - 1]);
                }
                if let Some((_, key, value)) = NEEDS.iter().find(|n| n.0 == p.key) {
                    g.set_number(key, *value);
                }
                let plant = grow(&m, Limits::default());
                let before = mesh(&m, &plant, Quality::High);
                let other = match p.holds {
                    Holds::Number { default, range, .. } => {
                        let up = f32::midpoint(default, range.1).ceil().min(range.1);
                        Value::Number(if up == default { range.0 } else { up })
                    }
                    Holds::Choice(names) => Value::Text(names[names.len() - 1].into()),
                    Holds::Color(_) => Value::Text("#123456".into()),
                };
                let mut changed = m.clone();
                (changed.generator_mut(id).unwrap())
                    .change(p.key, |s: &mut Setting| s.value = Some(other));
                let same = grow(&changed, Limits::default()) == plant;
                assert!(same, "{} on {kind:?} changes how it grows", p.key);
                let same = mesh(&changed, &plant, Quality::High) == before;
                assert!(!same, "{} on {kind:?} does nothing", p.key);
            }
        }
        let mut m = base.clone();
        let frond = m
            .generators()
            .iter()
            .find(|g| g.kind == Kind::Frond)
            .unwrap()
            .id;
        let plant = grow(&m, Limits::default());
        let before = mesh(&m, &plant, Quality::High);
        (m.generator_mut(frond).unwrap()).change("width", |s| s.along = Some(Curve::flat(1.)));
        assert!(mesh(&m, &plant, Quality::High) != before);
    }

    /// Without its shader, a card that faces the viewer stands still around the same middle.
    #[test]
    fn facing_cards_say_where_their_middle_is() {
        let mut m = Model::new("");
        let trunk = m.add(Kind::Branch, "", m.root()).unwrap();
        let leaf = m.add(Kind::Leaf, "", trunk).unwrap();
        let g = m.generator_mut(leaf).unwrap();
        g.set_number("count", 9.);
        g.set_choice("style", "facing");
        let plant = grow(&m, Limits::default());
        let out = mesh(&m, &plant, Quality::High);
        let section = out
            .sections
            .iter()
            .find(|s| s.surface == Surface::Card)
            .unwrap();
        let cards = out.indices[section.range()].as_chunks::<6>().0;
        assert_eq!(cards.len(), 9);
        for card in cards {
            let corners = card.map(|i| out.vertices[i as usize]);
            let middle =
                |v: &crate::Vertex| Vec3::from(v.position) - Vec3::new(v.turn[0], v.turn[1], 0.);
            assert!(corners.iter().all(|v| v.turn != [0.; 2]));
            let first = middle(&corners[0]);
            assert!(corners.iter().all(|v| middle(v).distance(first) < 1e-5));
        }
        let still = out.vertices.iter().filter(|v| v.turn == [0.; 2]).count();
        assert_eq!(still, out.vertices.len() - 9 * 4, "bark never turns");
    }

    /// A card covers the same place as the branch in its picture.
    #[test]
    fn cards_show_what_they_replace() {
        let mut m = zoo();
        let twig = m.generators()[2].id;
        let plant = grow(&m, Limits::default());
        let full = mesh(&m, &plant, Quality::High);
        let g = m.generator_mut(twig).unwrap();
        g.set_choice("cards", "always");
        g.set_number("pictures", 6.);
        let cards = mesh(&m, &plant, Quality::High);
        assert_eq!(
            cards.sections.len(),
            9,
            "cards, trunk, vine, canopy, four on bark and bare wood"
        );
        assert_eq!(cards.sections[1].surface, Surface::Card);
        // Those that bend have two rows.
        let corners = cards.sections[1].range().len();
        assert!((6 * 6..=6 * 12).contains(&corners), "{corners}");
        assert!(cards.triangles() * 2 < full.triangles());
        let atlas = cards.atlas.unwrap();
        let covered = atlas.color.iter().filter(|c| c[3] > 0).count();
        let share = covered as f32 / atlas.color.len() as f32;
        assert!((0.1..0.9).contains(&share), "{share}");
        for side in 0..3 {
            let gap = (full.bounds[1][side] - cards.bounds[1][side]).abs();
            assert!(gap < 0.8, "{gap}");
        }
        // Only at a distance.
        m.generator_mut(twig).unwrap().set_choice("cards", "far");
        assert!(mesh(&m, &plant, Quality::High) == full);
        assert!(mesh(&m, &plant, Quality::Medium).atlas.is_some());
    }

    #[test]
    fn billboards_are_two_pictures() {
        let m = (EXAMPLES[0].model)();
        let plant = grow(&m, Limits::default());
        let [far, near] = [Quality::Billboard, Quality::Low].map(|q| mesh(&m, &plant, q));
        assert_eq!(far.triangles(), 16);
        for side in 0..2 {
            for axis in 0..3 {
                let gap = (far.bounds[side][axis] - near.bounds[side][axis]).abs();
                assert!(gap < 0.6, "{gap}");
            }
        }
    }

    /// Nothing moves at the ground, and the wind moves everything else.
    #[test]
    fn wind_grows_with_the_height() {
        let m = zoo();
        let mesh = mesh(&m, &grow(&m, Limits::default()), Quality::High);
        let top = mesh.bounds[1][1];
        let sway = m.generators()[0].number("sway") * top;
        for v in &mesh.vertices {
            // Only the flutter may be negative, where a collar ends.
            let [sways, swings, flutters, phase] = v.wind;
            assert!(sways >= 0. && swings >= 0. && flutters >= -1. && phase >= 0.);
            assert!(v.wind.iter().all(|w| w.is_finite()));
            assert!(v.wind[0] <= sway + 1e-5 && v.wind[3] <= 1.);
            if v.position[1] <= 0. {
                assert_eq!(v.wind[0], 0.);
            }
        }
    }

    #[test]
    fn nothing_makes_an_empty_mesh() {
        let model = Model::new("Nothing");
        let m = mesh(&model, &grow(&model, Limits::default()), Quality::High);
        assert_eq!(m, Mesh::default());
    }

    /// Brushed colours are seen at every quality, on leaves, on cards of leaves, and on cards
    /// of twigs.
    #[test]
    fn brushed_colours_are_seen_at_every_quality() {
        let check = |name: &str| {
            let example = EXAMPLES.iter().find(|e| e.name == name).unwrap();
            let model = (example.model)();
            let mut stained = model.clone();
            let leaves = model.generators().iter().filter(|g| g.kind == Kind::Leaf);
            for id in leaves.map(|g| g.id).collect::<Vec<_>>() {
                stained.generator_mut(id).unwrap().brushed = vec![tree_model::Touch {
                    on: None,
                    place: 0.,
                    at: [0., 5., 0.],
                    radius: 60.,
                    effect: tree_model::Effect::Color([40, 60, 230]),
                    amount: 1.,
                }];
            }
            // How blue what is thin looks, by the middle of its triangles.
            let blue = |model: &Model, quality| {
                let plant = grow(model, Limits::default());
                let mesh = super::finished(model, &plant, quality, true);
                let (mut sum, mut count) = ([0_f64; 3], 0);
                for section in &mesh.sections {
                    if !section.surface.is_thin() {
                        continue;
                    }
                    let own = section.surface == Surface::Card && section.texture.is_none();
                    let indices = &mesh.indices[section.indices.start as usize..];
                    let count_of = section.indices.len();
                    for t in indices[..count_of].chunks(3) {
                        let corners = [t[0], t[1], t[2]].map(|i| mesh.vertices[i as usize]);
                        let mut color = corners[0].color.map(f64::from);
                        if let (true, Some(atlas)) = (own, &mesh.atlas) {
                            let uv = [0, 1].map(|i| corners.iter().map(|c| c.uv[i]).sum::<f32>());
                            let at = uv.map(|v| (v / 3. * atlas.size as f32) as usize);
                            let row = atlas.size as usize - 1 - at[1].min(atlas.size as usize - 1);
                            let texel = atlas.color[row * atlas.size as usize + at[0]];
                            if texel[3] < 200 {
                                continue;
                            }
                            (0..3).for_each(|i| color[i] *= f64::from(texel[i]) / 255.);
                        }
                        (0..3).for_each(|i| sum[i] += color[i]);
                        count += 1;
                    }
                }
                assert!(count > 20, "{name} {quality:?}: {count}");
                sum[2] / (sum[0] + sum[1] + sum[2])
            };
            for quality in [Quality::Low, Quality::Medium, Quality::High] {
                let [before, after] = [&model, &stained].map(|m| blue(m, quality));
                assert!(
                    after > 0.5 && before < 0.4,
                    "{name} {quality:?}: {before} {after}"
                );
            }
        };
        std::thread::scope(|s| {
            s.spawn(|| check("Oak"));
            check("Sakura");
        });
    }

    /// Whoever clicks on a trunk gets the place that they clicked, also at its wide foot.
    #[test]
    fn places_on_bark_are_found() {
        for name in ["Sakura", "Birch"] {
            let example = EXAMPLES.iter().find(|e| e.name == name).unwrap();
            let model = (example.model)();
            let plant = grow(&model, Limits::default());
            let mesh = super::finished(&model, &plant, Quality::High, true);
            let bark = mesh.sections.iter().find(|s| s.generator == 1).unwrap();
            assert_eq!(plant.parts[0].generator, 1);
            let high = mesh.bounds[1][1];
            let mut seen = 0;
            for t in mesh.indices[bark.range()]
                .chunks(3)
                .step_by(bark.range().len() / 3 / 90 + 1)
            {
                let [a, b, c] = corners(&mesh, t);
                let p = (a + b + c) / 3.;
                if p.y < 0.1 || p.y > high * 0.5 {
                    continue;
                }
                let (place, around) = locate(&model, &plant, 0, p, Quality::High).unwrap();
                let g = &model.generators()[1];
                let Shape::Branch(branch) = plant.parts[0].shape else {
                    panic!("it is a trunk");
                };
                let spine = plant.spine(&plant.parts[0]);
                let mut skin = Skin::new(&Bark::new(g, Quality::High), &branch, spine);
                if sculpted(model.generators(), &plant, 0) {
                    let of = model.generators();
                    skin = skin.on(super::form(of, &plant, 0, &branch, Quality::High));
                }
                let gap = skin.at(place, around).position.distance(p);
                // The middle of a triangle is a little inside of the round bark.
                assert!(gap < 0.16, "{name}: {gap} at {p}");
                seen += 1;
            }
            assert!(seen > 5, "{name}: {seen}");
        }
    }

    /// Twigs that lost their leaves to the brush show none on their cards.
    #[test]
    fn leaves_that_were_brushed_away_are_on_no_card() {
        for name in ["Sakura", "Oak"] {
            let example = EXAMPLES.iter().find(|e| e.name == name).unwrap();
            let model = (example.model)();
            // How much of the cards is covered, in square metres.
            let seen = |amount: f32, quality| {
                let mut model = model.clone();
                let leaves = model.generators().iter().filter(|g| g.kind == Kind::Leaf);
                for id in leaves.map(|g| g.id).collect::<Vec<_>>() {
                    model.generator_mut(id).unwrap().brushed = vec![tree_model::Touch {
                        on: None,
                        place: 0.,
                        at: [0., 5., 0.],
                        radius: 600.,
                        effect: tree_model::Effect::Density,
                        amount,
                    }];
                }
                let plant = grow(&model, Limits::default());
                let mesh = super::finished(&model, &plant, quality, true);
                let atlas = mesh.atlas.as_ref();
                let mut area = 0.;
                for section in mesh.sections.iter().filter(|s| s.surface == Surface::Card) {
                    let Some(atlas) = atlas.filter(|_| section.texture.is_none()) else {
                        continue;
                    };
                    let side = atlas.size as usize;
                    for t in mesh.indices[section.range()].chunks(3) {
                        let [a, b, c] = corners(&mesh, t);
                        let uv = |i: usize| mesh.vertices[t[i] as usize].uv;
                        let mut hits = 0;
                        for i in 0..8 {
                            for j in 0..8 - i {
                                let (x, y) = ((i as f32 + 0.3) / 8., (j as f32 + 0.3) / 8.);
                                let [u, v] = [0, 1]
                                    .map(|k| uv(0)[k] * (1. - x - y) + uv(1)[k] * x + uv(2)[k] * y);
                                let at = |v: f32| ((v * side as f32) as usize).min(side - 1);
                                let texel = atlas.color[(side - 1 - at(v)) * side + at(u)];
                                hits += usize::from(texel[3] > 100);
                            }
                        }
                        area += (b - a).cross(c - a).length() * 0.5 * hits as f32 / 36.;
                    }
                }
                area
            };
            for quality in [Quality::Low, Quality::Medium] {
                let [bare, thin, full] = [-1., -0.6, 0.].map(|by| seen(by, quality));
                let text = format!("{name} {quality:?}: {bare} {thin} {full}");
                assert!(
                    full > 1. && bare < full * 0.25 && thin < full * 0.8,
                    "{text}"
                );
                assert!(bare < thin, "{text}");
            }
        }
    }

    /// One can look into a hollow: nothing is in front of its walls, not even moss.
    #[test]
    fn hollows_are_open() {
        for body in ["round", "sculpted"] {
            for quality in [Quality::Low, Quality::Medium, Quality::High] {
                let (mut model, _) = trunk(|g| {
                    g.set_choice("body", body);
                    for (key, value) in [("radius", 0.4), ("length", 5.), ("angle", 0.)] {
                        g.set_number(key, value);
                    }
                });
                let trunk = model.generators()[1].id;
                let knot = model.add(Kind::Knot, "", trunk).unwrap();
                let g = model.generator_mut(knot).unwrap();
                g.set_choice("form", "hollow");
                let place = [("count", 1.), ("first", 0.5), ("last", 0.5), ("size", 0.4)];
                for (key, value) in place {
                    g.set_number(key, value);
                }
                let moss = model.add(Kind::Shell, "", trunk).unwrap();
                let g = model.generator_mut(moss).unwrap();
                g.set_number("cover", 1.);
                let plant = grow(&model, Limits::default());
                let part = plant
                    .parts
                    .iter()
                    .find(|p| matches!(p.shape, Shape::Knot(_)))
                    .unwrap();
                let Shape::Knot(mark) = part.shape else {
                    panic!()
                };
                let on = plant.sample(&plant.parts[0], part.place).unwrap();
                let (sin, cos) = libm::sincosf(mark.around);
                let out = on.rotation * Vec3::new(cos, sin, 0.);
                // Looks from outside to the middle of the trunk.
                let from = on.position + out * 3.;
                let mesh = mesh(&model, &plant, quality);
                let mut first = f32::INFINITY;
                for t in mesh.indices.as_chunks::<3>().0 {
                    let [a, b, c] = corners(&mesh, t);
                    let normal = (b - a).cross(c - a);
                    let far = (from - a).dot(normal) / out.dot(normal);
                    let at = from - out * far;
                    let within = [(a, b), (b, c), (c, a)]
                        .iter()
                        .all(|(p, q)| (*q - *p).cross(at - *p).dot(normal) >= 0.);
                    if within && far > 0. {
                        first = first.min(far);
                    }
                }
                // The bark is at 2.6.
                assert!((2.75..3.4).contains(&first), "{body} {quality:?}: {first}");
            }
        }
    }

    /// A thick branch widens where it leaves its parent, and its bark there is not in the air.
    #[test]
    fn thick_branches_have_a_collar() {
        for quality in [Quality::Medium, Quality::High, Quality::Cinematic] {
            let count = |blend: f32| {
                let (mut model, _) = trunk(|g| {
                    for (key, value) in [("radius", 0.4), ("length", 6.), ("angle", 0.)] {
                        g.set_number(key, value);
                    }
                });
                let on = model.generators()[1].id;
                let id = model.add(Kind::Branch, "", on).unwrap();
                let g = model.generator_mut(id).unwrap();
                let numbers = [
                    ("count", 1.),
                    ("first", 0.5),
                    ("last", 0.5),
                    ("radius", 0.15),
                    ("length", 2.),
                    ("blend", blend),
                ];
                for (key, value) in numbers {
                    g.set_number(key, value);
                }
                let plant = grow(&model, Limits::default());
                let branch = plant.parts[1];
                let spine = plant.spine(&branch);
                let from = spine[0].position;
                // Level, and to the side of the branch.
                let side = (spine[1].position - from).cross(Vec3::Y).normalize();
                let mesh = mesh(&model, &plant, quality);
                // The farthest that corners of the branch on the bark of the trunk are from it.
                let axis = |p: Vec3| {
                    let spine = plant.spine(&plant.parts[0]);
                    let gap = |q: &tree_grow::Point| q.position.distance(p);
                    spine.iter().map(gap).fold(f32::INFINITY, f32::min)
                };
                let own = mesh.vertices.iter().filter(|v| v.wind[3] == branch.phase);
                let places = own.map(|v| Vec3::from(v.position));
                let foot = places.filter(|p| axis(*p) < 0.46);
                (
                    foot.map(|p| (p - from).dot(side).abs()).fold(0., f32::max),
                    mesh.indices.len(),
                )
            };
            let ((plain, few), (wide, many)) = (count(0.), count(1.));
            assert!(wide > plain + 0.04, "{quality:?}: {plain} {wide}");
            assert!(many > few, "{quality:?}");
        }
    }
}
