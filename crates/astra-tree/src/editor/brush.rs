//! The brush that changes twigs and leaves where it goes: how many there are, their colour, their
//! size, and the way they grow.
use super::document::Document;
use super::hand::Tools;
use super::viewer::{Lens, apart};
use astra::reactive::{Signal, batch, signal, untrack};
use astra::{Color, Point};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use tree_grow::{Limits, Part, Plant, Shape, Vec3, grow};
use tree_model::{Effect, GeneratorId, Kind, MAX_LIMBS, MAX_TOUCHES, Model, Touch};

/// How large the brush can be, in pixels.
pub const SIZES: (f64, f64) = (10., 250.);
/// How close to the pointer something must be to be what it points at, in pixels.
const NEAR: f32 = 12.;
/// Not more marks than this for what comes and goes.
const MARKS: usize = 4000;

/// What the brush changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Density,
    Color,
    Size,
    Comb,
}
impl Mode {
    pub const ALL: [Self; 4] = [Self::Density, Self::Color, Self::Size, Self::Comb];
    /// What both ways to use it are called.
    pub fn ways(self) -> [&'static str; 2] {
        match self {
            Self::Density => ["More", "Fewer"],
            Self::Color => ["Paint", "Erase"],
            Self::Size => ["Larger", "Smaller"],
            Self::Comb => ["Comb", "Relax"],
        }
    }
}
/// Colours that leaves have, to begin with.
pub const COLORS: [u32; 8] = [
    0xF2C230, 0xE8892B, 0xC8402A, 0x8E2F3F, 0x9CB83A, 0x3F6B2C, 0x8A5A33, 0xF4EDE4,
];

/// What a stroke does to a part: from where to where it reaches, and the colour to show it in.
#[derive(Clone, Copy)]
pub struct Mark {
    pub from: Vec3,
    pub to: Vec3,
    pub color: Color,
}
/// For what comes and what goes.
pub const COMES: u32 = 0x7BE07B;
pub const GOES: u32 = 0xFF6B5E;

/// How the brush is set, and what it is doing.
#[derive(Clone, Copy)]
pub struct Brush {
    pub mode: Signal<Mode>,
    pub color: Signal<Color>,
    /// Whether the editor for the colour is open.
    pub picking: Signal<bool>,
    /// Twigs, in place of leaves and blossoms.
    pub twigs: Signal<bool>,
    /// The second way to use it, which takes away.
    pub fewer: Signal<bool>,
    /// From its middle to its edge, in pixels.
    pub size: Signal<f64>,
    /// How much one stroke does, in percent.
    pub strength: Signal<f64>,
    /// Where the pointer is.
    pub at: Signal<Option<Point>>,
    /// What this stroke changes.
    pub marks: Signal<Rc<Vec<Mark>>>,
}
impl Brush {
    pub fn new() -> Self {
        Self {
            mode: signal(Mode::Density),
            color: signal(Color::from_hex(COLORS[0])),
            picking: signal(false),
            twigs: signal(false),
            fewer: signal(false),
            size: signal(55.),
            strength: signal(50.),
            at: signal(None),
            marks: signal(Rc::default()),
        }
    }
    /// Whether it goes over twigs. Colours are for leaves only.
    pub fn is_for_twigs(self) -> bool {
        self.twigs.get() && self.mode.get() != Mode::Color
    }
    pub fn resize(self, by: f64) {
        self.size.update(|s| *s = (*s * by).clamp(SIZES.0, SIZES.1));
    }
}

/// The generators that a brush changes. With `whole`, leaves in a picture are changed with
/// the twig that it shows.
pub fn targets(
    model: &Model,
    selected: Option<GeneratorId>,
    (twigs, whole): (bool, bool),
) -> Vec<GeneratorId> {
    let above = |id: GeneratorId| {
        let up = |id: &GeneratorId| model.generator(*id)?.parent;
        std::iter::successors(Some(id), up).filter_map(|id| model.generator(id))
    };
    let seen = |id| above(id).all(|g| !g.hidden);
    let is_leaf = |kind| matches!(kind, Kind::Leaf | Kind::Blob | Kind::Mesh);
    let mut out = Vec::new();
    for g in model.generators().iter().filter(|g| seen(g.id)) {
        if !is_leaf(g.kind) {
            continue;
        }
        let of = if twigs {
            // What carries leaves, but for trunks and limbs that were drawn.
            let on = g.parent.and_then(|p| model.generator(p));
            on.filter(|on| {
                let ground = on.parent.is_none_or(|p| p == model.root());
                on.kind == Kind::Branch && !ground && on.drawn.is_empty()
            })
        } else {
            // Leaves in a picture come and go with their twig.
            let cards = |b: &&_| -> bool {
                let b: &tree_model::Generator = b;
                whole && b.kind == Kind::Branch && matches!(b.choice("cards"), "games" | "always")
            };
            Some(above(g.id).filter(cards).last().unwrap_or(g))
        };
        if let Some(of) = of.filter(|of| !out.contains(&of.id)) {
            out.push(of.id);
        }
    }
    // Whoever selects one of them means only that.
    match selected.filter(|id| out.contains(id)) {
        Some(id) => vec![id],
        None => out,
    }
}

/// The plant without a surface, which the brush and stamps can reach.
pub struct Field {
    pub plant: Plant,
    pub scale: f32,
}
impl Field {
    /// Kept until something else is asked for, as the pointer asks with every move.
    pub fn of(model: &Rc<Model>) -> Rc<Self> {
        thread_local! {
            static LAST: RefCell<Option<(Rc<Model>, Rc<Field>)>> = const { RefCell::new(None) };
        }
        LAST.with_borrow_mut(|last| {
            if let Some((of, field)) = last
                && Rc::ptr_eq(of, model)
            {
                return field.clone();
            }
            // As the viewport shows it while there is a tool in the hand.
            let mut made = (**model).clone();
            made.life = tree_model::Life::default();
            let field = Rc::new(Self {
                plant: grow(&made, Limits::default()),
                scale: model.generators()[0].number("scale").max(1e-6),
            });
            *last = Some((model.clone(), field.clone()));
            field
        })
    }
    /// The front of the plant under the pointer, or what is close enough for the brush.
    fn hit(&self, lens: &Lens, p: Point, reach: f32) -> Option<Vec3> {
        let mut best: Option<((bool, f32), Vec3)> = None;
        let mut see = |q: Vec3| {
            let Some(gap) = lens.see(q).map(|at| apart(at, p)).filter(|g| *g <= reach) else {
                return;
            };
            let beside = gap > NEAR;
            let rank = (beside, if beside { gap } else { lens.depth(q) });
            if best.is_none_or(|b| rank < b.0) {
                best = Some((rank, q));
            }
        };
        for part in &self.plant.parts {
            match part.shape {
                Shape::Branch(_) => {
                    let spine = self.plant.spine(part);
                    spine.iter().for_each(|q| see(q.position));
                }
                _ => {
                    if let Some(q) = place(&self.plant, part) {
                        see(q);
                    }
                }
            }
        }
        best.map(|b| b.1)
    }
    /// A dab that moves with the wood below the parts of a generator.
    fn touch(
        &self,
        model: &Model,
        id: GeneratorId,
        (middle, radius): (Vec3, f32),
        effect: Effect,
    ) -> Touch {
        let loose = Touch {
            on: None,
            place: 0.,
            at: (middle / self.scale).to_array(),
            radius: (radius / self.scale).clamp(1e-3, 100.),
            effect,
            amount: 0.,
        };
        // Few and thick ones, which nobody brushes away.
        let mut above = model.generator(id).and_then(|g| g.parent);
        while let Some(g) = above.and_then(|id| model.generator(id)) {
            above = g.parent;
            let index = model.generators().iter().position(|o| o.id == g.id);
            let parts = self.plant.parts.iter();
            let parts = parts.filter(|p| Some(p.generator as usize) == index);
            let parts: Vec<&Part> = parts
                .filter(|p| !self.plant.spine(p).is_empty())
                .take(MAX_LIMBS + 1)
                .collect();
            if parts.is_empty() || parts.len() > MAX_LIMBS {
                continue;
            }
            let places = parts.iter().flat_map(|part| {
                let spine = self.plant.spine(part).iter().enumerate();
                spine.map(move |(i, p)| (p.position.distance_squared(middle), *part, i))
            });
            if let Some((_, part, i)) = places.min_by(|a, b| a.0.total_cmp(&b.0)) {
                let spine = self.plant.spine(part);
                let off = spine[i].rotation.conjugate() * (middle - spine[i].position);
                return Touch {
                    on: Some(part.key),
                    place: i as f32 / (spine.len().max(2) - 1) as f32,
                    at: (off / self.scale).to_array(),
                    effect: match effect {
                        Effect::Comb(way) => {
                            let way = spine[i].rotation.conjugate() * Vec3::from(way);
                            Effect::Comb(way.to_array())
                        }
                        other => other,
                    },
                    ..loose
                };
            }
        }
        loose
    }
}
/// Where a part starts.
fn place(plant: &Plant, part: &Part) -> Option<Vec3> {
    match part.shape {
        Shape::Branch(_) => plant.spine(part).first().map(|p| p.position),
        Shape::Leaf(l) => Some(l.position),
        Shape::Blob(b) => Some(b.position),
        Shape::Mesh(m) => Some(m.position),
        _ => None,
    }
}
/// Where a part ends.
fn end(plant: &Plant, part: &Part) -> Option<Vec3> {
    match part.shape {
        Shape::Branch(_) => plant.spine(part).last().map(|p| p.position),
        Shape::Leaf(l) => Some(l.position + l.rotation * Vec3::Z * l.size.y),
        _ => place(plant, part),
    }
}
/// What differs between two plants, of some generators.
fn changes(ids: &[GeneratorId], model: &Model, old: &Plant, new: &Plant) -> Vec<Mark> {
    type Seen = (Vec3, Vec3, Option<[u8; 4]>);
    let of = |plant: &Plant| -> BTreeMap<u64, Seen> {
        let ours = |p: &Part| ids.contains(&model.generators()[p.generator as usize].id);
        let parts = plant.parts.iter().enumerate().filter(|(_, p)| ours(p));
        let seen = parts.filter_map(|(i, p)| {
            let stain = plant.stains.get(&(i as u32)).copied();
            Some((p.key, (place(plant, p)?, end(plant, p)?, stain)))
        });
        seen.collect()
    };
    let (old, new) = (of(old), of(new));
    let dot = |from: Vec3, color| Mark {
        from,
        to: from,
        color: Color::from_hex(color),
    };
    let gone = old.iter().filter(|(k, _)| !new.contains_key(k));
    let mut all: Vec<Mark> = gone.map(|(_, p)| dot(p.0, GOES)).collect();
    all.extend(new.iter().filter_map(|(k, &(from, to, stain))| {
        let Some(before) = old.get(k) else {
            return Some(dot(from, COMES));
        };
        if before.2 != stain {
            // Without a colour, it has its own again.
            let color = stain.map_or(Color::WHITE, |[r, g, b, _]| Color::from_rgb8(r, g, b));
            return Some(Mark {
                from,
                to: from,
                color,
            });
        }
        // Those that only went along with their twig are not new.
        let moved = (to - from).distance(before.1 - before.0) > 1e-3;
        let color = Color::from_hex(COMES);
        moved.then_some(Mark { from, to, color })
    }));
    // Spread over all of them where there are too many to show.
    let step = all.len().div_ceil(MARKS).max(1);
    all.into_iter().step_by(step).collect()
}

/// A stroke that goes on.
#[derive(Clone)]
pub struct Stroke {
    before: Rc<Model>,
    ids: Vec<GeneratorId>,
    fewer: bool,
    last: Point,
    /// The depth stays while the pointer crosses gaps.
    middle: Vec3,
}
impl Stroke {
    /// Begins where something of the plant is under the pointer.
    pub fn begin(
        (document, t): (Document, Tools),
        lens: &Lens,
        p: Point,
        other: bool,
    ) -> Option<Self> {
        let before = document.model.get_untracked();
        let brush = t.brush;
        let reach = brush.size.get_untracked() as f32;
        let middle = Field::of(&before).hit(lens, p, reach)?;
        let selected = untrack(|| document.selected());
        let twigs = untrack(|| brush.is_for_twigs());
        let whole = brush.mode.get_untracked() != Mode::Color;
        let ids = targets(&before, selected, (twigs, whole));
        if ids.is_empty() {
            let text = if twigs {
                "There are no twigs that carry leaves. Click Twigs in the library, and then Leaves"
            } else {
                "There are no leaves yet. Click Leaves in the library"
            };
            document.note.set(Some((false, text.into())));
            return None;
        }
        let mut stroke = Self {
            before,
            ids,
            fewer: brush.fewer.get_untracked() != other,
            last: p,
            middle,
        };
        stroke.dab((document, t), lens, p);
        Some(stroke)
    }
    /// Goes on to a place, with dabs on the way.
    pub fn go(&mut self, by: (Document, Tools), lens: &Lens, p: Point) {
        let step = (by.1.brush.size.get_untracked() as f32 * 0.4).max(3.);
        let (from, far) = (self.last, apart(self.last, p));
        for i in 1..=(far / step) as usize {
            let at = from + (p - from) * (i as f32 * step / far);
            self.dab(by, lens, at);
            self.last = at;
        }
    }
    fn dab(&mut self, (document, t): (Document, Tools), lens: &Lens, p: Point) {
        let brush = t.brush;
        let size = brush.size.get_untracked() as f32;
        let field = Field::of(&self.before);
        if let Some(hit) = field.hit(lens, p, size) {
            self.middle = hit;
        }
        let Some(middle) = lens.beside(p, self.middle) else {
            return;
        };
        let effect = match brush.mode.get_untracked() {
            Mode::Density => Effect::Density,
            Mode::Color => {
                let [r, g, b, _] = brush.color.get_untracked().to_rgba8();
                Effect::Color([r, g, b])
            }
            Mode::Size => Effect::Size,
            Mode::Comb => {
                let from = lens.beside(self.last, self.middle);
                let way = from.map_or(Vec3::ZERO, |from| middle - from);
                // It is not known yet where the pointer goes.
                if way.length_squared() < 1e-10 && !self.fewer {
                    return;
                }
                Effect::Comb(way.normalize_or(Vec3::Y).to_array())
            }
        };
        let radius = size / lens.pixels(lens.depth(middle));
        let strength = brush.strength.get_untracked() as f32 / 100.;
        // About three dabs of a stroke lie on each other, and sizes and colours add up.
        let strength = match effect {
            Effect::Size => strength * 0.16,
            Effect::Color(_) => 1. - (1. - strength).powf(1. / 3.),
            Effect::Density | Effect::Comb(_) => strength,
        };
        let model = t.draft.get_untracked();
        let mut model = model.map_or_else(|| (*self.before).clone(), |m| (*m).clone());
        for &id in &self.ids {
            let mut touch = field.touch(&self.before, id, (middle, radius), effect);
            touch.amount = if self.fewer { -strength } else { strength };
            if let (Effect::Comb(way), true) = (&mut touch.effect, self.fewer) {
                // It has no way when it lets go, so that dabs can become one.
                *way = [0., 1., 0.];
            }
            let Some(g) = model.generator_mut(id) else {
                continue;
            };
            Touch::add(&mut g.brushed, touch);
            if g.brushed.len() > MAX_TOUCHES {
                let text = "The brush was used too often here. Reset it, or use a larger one";
                document.note.set(Some((true, text.into())));
                return;
            }
        }
        let grown = grow(&model, Limits::default());
        let marks = changes(&self.ids, &model, &field.plant, &grown);
        batch(|| {
            t.draft.set(Some(Rc::new(model)));
            brush.marks.set(Rc::new(marks));
        });
    }
}

/// Whether the brush was used anywhere.
pub fn is_used(document: Document) -> bool {
    let used = |m: &Rc<Model>| m.generators().iter().any(|g| !g.brushed.is_empty());
    document.model.with(used)
}
/// Takes back all that was brushed, or only that on one generator.
pub fn reset(document: Document, only: Option<GeneratorId>) {
    document.step(|m| {
        let ids: Vec<_> = m.generators().iter().map(|g| g.id).collect();
        for id in ids.into_iter().filter(|id| only.is_none_or(|o| o == *id)) {
            if let Some(g) = m.generator_mut(id) {
                g.brushed.clear();
            }
        }
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_model::examples::EXAMPLES;

    fn example(name: &str) -> Model {
        (EXAMPLES.iter().find(|e| e.name == name).unwrap().model)()
    }

    #[test]
    fn the_brush_finds_twigs_and_leaves() {
        for (name, twigs, to) in [
            (
                "Sakura",
                false,
                &["Blossoms", "Young leaves", "Summer leaves"][..],
            ),
            ("Sakura", true, &["Twigs"]),
            ("Palm", true, &[]),
        ] {
            let m = example(name);
            let found = targets(&m, None, (twigs, true));
            let names = found.iter().map(|id| &m.generator(*id).unwrap().name[..]);
            assert_eq!(names.collect::<Vec<_>>(), to, "{name}");
        }
        let m = example("Sakura");
        let blossoms = targets(&m, None, (false, true))[0];
        assert_eq!(targets(&m, Some(blossoms), (false, true)), [blossoms]);
        assert_eq!(targets(&m, Some(m.root()), (false, true)).len(), 3);
        // Every example that has leaves can be brushed.
        for e in EXAMPLES {
            let m = (e.model)();
            let leaves = m.generators().iter().any(|g| g.kind == Kind::Leaf);
            assert!(
                !leaves || !targets(&m, None, (false, true)).is_empty(),
                "{}",
                e.name
            );
        }
    }

    #[test]
    fn dabs_hold_on_to_wood_that_stays() {
        let m = Rc::new(example("Sakura"));
        let field = Field::of(&m);
        let id = targets(&m, None, (false, true))[0];
        let parts = field.plant.parts.iter().filter(|p| p.key != 0);
        let leaf = parts.rev().find_map(|p| place(&field.plant, p)).unwrap();
        let touch = field.touch(&m, id, (leaf, 0.5), Effect::Comb([0., 1., 0.]));
        let on = field.plant.parts.iter().find(|p| Some(p.key) == touch.on);
        let on = on.unwrap();
        assert_eq!(m.generators()[on.generator as usize].name, "Boughs");
        let at = field.plant.sample(on, touch.place).unwrap();
        let back = at.position + at.rotation * Vec3::from(touch.at) * field.scale;
        assert!(back.distance(leaf) < 1e-3);
        let Effect::Comb(way) = touch.effect else {
            panic!("it combs");
        };
        assert!((at.rotation * Vec3::from(way)).distance(Vec3::Y) < 1e-3);
    }
}
