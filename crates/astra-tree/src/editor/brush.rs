//! The brush that lets more or fewer twigs and leaves grow where it goes.
use super::document::Document;
use super::hand::Tools;
use super::viewer::{Lens, apart};
use astra::Point;
use astra::reactive::{Signal, batch, signal, untrack};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use tree_grow::{Limits, Part, Plant, Shape, Vec3, grow};
use tree_model::{GeneratorId, Kind, MAX_LIMBS, MAX_TOUCHES, Model, Touch};

/// How large the brush can be, in pixels.
pub const SIZES: (f64, f64) = (10., 250.);
/// How close to the pointer something must be to be what it points at, in pixels.
const NEAR: f32 = 12.;
/// Not more marks than this for what comes and goes.
const MARKS: usize = 4000;

/// How the brush is set, and what it is doing.
#[derive(Clone, Copy)]
pub struct Brush {
    /// Twigs, in place of leaves and blossoms.
    pub twigs: Signal<bool>,
    /// Takes away, in place of adding.
    pub fewer: Signal<bool>,
    /// From its middle to its edge, in pixels.
    pub size: Signal<f64>,
    /// How much one stroke does, in percent.
    pub strength: Signal<f64>,
    /// Where the pointer is.
    pub at: Signal<Option<Point>>,
    /// What this stroke adds, and what it takes away.
    pub marks: Signal<Rc<Vec<(Vec3, bool)>>>,
}
impl Brush {
    pub fn new() -> Self {
        Self {
            twigs: signal(false),
            fewer: signal(false),
            size: signal(55.),
            strength: signal(50.),
            at: signal(None),
            marks: signal(Rc::default()),
        }
    }
    pub fn resize(self, by: f64) {
        self.size.update(|s| *s = (*s * by).clamp(SIZES.0, SIZES.1));
    }
}

/// The generators that a brush changes.
pub fn targets(model: &Model, selected: Option<GeneratorId>, twigs: bool) -> Vec<GeneratorId> {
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
                b.kind == Kind::Branch && matches!(b.choice("cards"), "games" | "always")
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

/// What the brush can reach.
struct Field {
    plant: Plant,
    scale: f32,
}
impl Field {
    /// Kept until something else is asked for, as the pointer asks with every move.
    fn of(model: &Rc<Model>) -> Rc<Self> {
        thread_local! {
            static LAST: RefCell<Option<(Rc<Model>, Rc<Field>)>> = const { RefCell::new(None) };
        }
        LAST.with_borrow_mut(|last| {
            if let Some((of, field)) = last
                && Rc::ptr_eq(of, model)
            {
                return field.clone();
            }
            let field = Rc::new(Self {
                plant: grow(model, Limits::default()),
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
    fn touch(&self, model: &Model, id: GeneratorId, middle: Vec3, radius: f32) -> Touch {
        let loose = Touch {
            on: None,
            place: 0.,
            at: (middle / self.scale).to_array(),
            radius: (radius / self.scale).clamp(1e-3, 100.),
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
/// What is in one plant and not in the other, of some generators.
fn changes(ids: &[GeneratorId], model: &Model, old: &Plant, new: &Plant) -> Vec<(Vec3, bool)> {
    let of = |plant: &Plant| -> BTreeMap<u64, Vec3> {
        let ours = |p: &&Part| ids.contains(&model.generators()[p.generator as usize].id);
        let parts = plant.parts.iter().filter(ours);
        parts
            .filter_map(|p| Some((p.key, place(plant, p)?)))
            .collect()
    };
    let (old, new) = (of(old), of(new));
    let gone = old.iter().filter(|(k, _)| !new.contains_key(k));
    let gone = gone.map(|(_, p)| (*p, false));
    let come = new.iter().filter(|(k, _)| !old.contains_key(k));
    let all: Vec<_> = gone.chain(come.map(|(_, p)| (*p, true))).collect();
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
        let ids = targets(&before, selected, brush.twigs.get_untracked());
        if ids.is_empty() {
            let text = if brush.twigs.get_untracked() {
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
        let radius = size / lens.pixels(lens.depth(middle));
        let strength = brush.strength.get_untracked() as f32 / 100.;
        let model = t.draft.get_untracked();
        let mut model = model.map_or_else(|| (*self.before).clone(), |m| (*m).clone());
        for &id in &self.ids {
            let mut touch = field.touch(&self.before, id, middle, radius);
            touch.amount = if self.fewer { -strength } else { strength };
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
            ("Sakura", false, &["Blossoms", "Young leaves"][..]),
            ("Sakura", true, &["Twigs"]),
            ("Palm", true, &[]),
        ] {
            let m = example(name);
            let found = targets(&m, None, twigs);
            let names = found.iter().map(|id| &m.generator(*id).unwrap().name[..]);
            assert_eq!(names.collect::<Vec<_>>(), to, "{name}");
        }
        let m = example("Sakura");
        let blossoms = targets(&m, None, false)[0];
        assert_eq!(targets(&m, Some(blossoms), false), [blossoms]);
        assert_eq!(targets(&m, Some(m.root()), false).len(), 2);
        // Every example that has leaves can be brushed.
        for e in EXAMPLES {
            let m = (e.model)();
            let leaves = m.generators().iter().any(|g| g.kind == Kind::Leaf);
            assert!(
                !leaves || !targets(&m, None, false).is_empty(),
                "{}",
                e.name
            );
        }
    }

    #[test]
    fn dabs_hold_on_to_wood_that_stays() {
        let m = Rc::new(example("Sakura"));
        let field = Field::of(&m);
        let id = targets(&m, None, false)[0];
        let parts = field.plant.parts.iter().filter(|p| p.key != 0);
        let leaf = parts.rev().find_map(|p| place(&field.plant, p)).unwrap();
        let touch = field.touch(&m, id, leaf, 0.5);
        let on = field.plant.parts.iter().find(|p| Some(p.key) == touch.on);
        let on = on.unwrap();
        assert_eq!(m.generators()[on.generator as usize].name, "Boughs");
        let at = field.plant.sample(on, touch.place).unwrap();
        let back = at.position + at.rotation * Vec3::from(touch.at) * field.scale;
        assert!(back.distance(leaf) < 1e-3);
    }
}
