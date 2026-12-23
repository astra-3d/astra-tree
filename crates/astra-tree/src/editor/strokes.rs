//! Drawing limbs with the pointer, over the plant in the viewport.
//!
//! What is drawn becomes [`Limb`]s of the selected generator. If its limbs grew by chance until
//! then, they are taken over as they are with the first change, so nothing disappears.
use super::document::Document;
use super::parts::Paint;
use super::viewer::{Lens, Options, apart};
use astra::reactive::{Signal, batch, signal, untrack};
use astra::ui::{Element, Event, EventCx};
use astra::{Color, CursorIcon, Key, NamedKey, Point, PointerButton};
use glam::{Vec3, Vec4};
use std::cell::RefCell;
use std::rc::Rc;
use tree_grow::Part;
use tree_grow::trace::{Skeleton, bend, closest, on_path, thinned, trace};
use tree_model::{GeneratorId, Kind, Limb, MAX_LIMBS, Model, ModelError};

/// How far beside something the pointer may be, in pixels.
const REACH: f32 = 7.;
/// How far it moves before a click is a drag.
const STILL: f32 = 4.;
/// Numbers of new limbs start here, where no limb that grew by chance has one.
const NEW: u32 = 1 << 20;

/// A limb, and one of its points.
type Pick = (usize, Option<usize>);

/// What the pointer does, and what is chosen.
#[derive(Clone, Copy)]
pub struct Strokes {
    /// Whether the pointer draws.
    pub on: Signal<bool>,
    /// The generator of the chosen limb, its place there, and one of its points.
    picked: Signal<Option<(GeneratorId, Pick)>>,
    /// The limb under the pointer.
    hovered: Signal<Option<usize>>,
    /// The path that is being drawn, in metres.
    line: Signal<Rc<Vec<Vec3>>>,
    /// The model with the point where it is dragged to.
    draft: Signal<Option<Rc<Model>>>,
}
impl Strokes {
    pub fn new() -> Self {
        Self {
            on: signal(false),
            picked: signal(None),
            hovered: signal(None),
            line: signal(Rc::default()),
            draft: signal(None),
        }
    }
    /// The chosen limb of the selected generator, as long as it is there.
    pub fn picked(self, document: Document) -> Option<Pick> {
        let (id, pick) = self.picked.get()?;
        let here = self.on.get() && document.selected() == Some(id);
        let Pad::Ready(board) = &*Pad::now(document, self) else {
            return None;
        };
        let limb = board.limbs.get(pick.0).filter(|_| here)?;
        let point = pick.1.filter(|i| *i < limb.points.len());
        Some((pick.0, point))
    }
    fn pick(self, document: Document, pick: Option<Pick>) {
        let id = untrack(|| document.selected());
        self.picked.set_if_changed(id.zip(pick));
    }
}

/// The generator that can be drawn on, or why there is none.
pub enum Pad {
    Ready(Board),
    /// Something else is selected.
    Other,
    /// There are more branches than anyone draws.
    Crowded(usize),
}
/// Everything that is needed to draw on a generator.
pub struct Board {
    id: GeneratorId,
    skeleton: Skeleton,
    /// The limbs with the points that can be dragged.
    limbs: Vec<Limb>,
    /// The size of the plant, by which the limbs in the model are smaller.
    scale: f32,
    /// Whether they grow from the ground.
    ground: bool,
}
impl Pad {
    pub fn of(model: &Model, id: Option<GeneratorId>) -> Self {
        let g = id.and_then(|id| model.generator(id));
        let Some(g) = g.filter(|g| g.kind == Kind::Branch) else {
            return Self::Other;
        };
        let limbs = match trace(model, g.id) {
            Ok(limbs) => limbs,
            Err(count) => return Self::Crowded(count),
        };
        let Some(skeleton) = Skeleton::new(model, g.id) else {
            return Self::Other;
        };
        let parent = g.parent.and_then(|p| model.generator(p));
        Self::Ready(Board {
            id: g.id,
            skeleton,
            limbs,
            scale: model.generators()[0].number("scale").max(1e-6),
            ground: parent.is_some_and(|p| p.kind == Kind::Tree),
        })
    }
    /// The same, kept until something else is asked for, as the pointer asks with every move.
    fn kept(model: &Rc<Model>, id: Option<GeneratorId>) -> Rc<Self> {
        type Last = Option<(Rc<Model>, Option<GeneratorId>, Rc<Pad>)>;
        thread_local! {
            static LAST: RefCell<Last> = const { RefCell::new(None) };
        }
        LAST.with_borrow_mut(|last| {
            if let Some((of, on, pad)) = last
                && Rc::ptr_eq(of, model)
                && *on == id
            {
                return pad.clone();
            }
            let pad = Rc::new(Self::of(model, id));
            *last = Some((model.clone(), id, pad.clone()));
            pad
        })
    }
    /// As it is now, with what is being dragged.
    fn now(document: Document, strokes: Strokes) -> Rc<Self> {
        let model = strokes.draft.get();
        let model = model.unwrap_or_else(|| document.model.get());
        Self::kept(&model, document.selected())
    }
}

/// Wood under the pointer.
#[derive(Clone, Copy)]
struct Wood {
    /// Its place in the limbs. Without one, it is what they grow on.
    limb: Option<usize>,
    /// In the middle of the wood.
    place: Vec3,
    radius: f32,
}
/// What is under the pointer.
#[derive(Clone, Copy)]
enum Hit {
    Point(usize, usize),
    Wood(Wood),
}

impl Board {
    fn point(&self, limb: usize, i: usize) -> Vec3 {
        Vec4::from(self.limbs[limb].points[i]).truncate() * self.scale
    }
    fn hit(&self, lens: &Lens, p: Point, picked: Option<usize>) -> Option<Hit> {
        if let Some(limb) = picked.filter(|&l| l < self.limbs.len()) {
            let gap = |i: usize| Some(apart(lens.see(self.point(limb, i))?, p));
            let points = (0..self.limbs[limb].points.len()).filter_map(|i| Some((gap(i)?, i)));
            let near = points.min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, i)) = near.filter(|n| n.0 <= REACH + 2.) {
                return Some(Hit::Point(limb, i));
            }
        }
        let limbs = self.skeleton.limbs().enumerate();
        let limbs = limbs.map(|(i, part)| (Some(i), part));
        let all = limbs.chain(self.skeleton.hosts().map(|part| (None, part)));
        self.wood(lens, p, all, REACH).map(Hit::Wood)
    }
    /// The wood at a point: the one that is met first, or passed closest.
    fn wood<'a>(
        &'a self,
        lens: &Lens,
        p: Point,
        all: impl Iterator<Item = (Option<usize>, &'a Part)>,
        reach: f32,
    ) -> Option<Wood> {
        let mut best: Option<((f32, f32), Wood)> = None;
        for (limb, part) in all {
            // Of one branch the place under the pointer, however thick it is.
            let mut own: Option<(f32, f32, Wood)> = None;
            for pair in self.skeleton.plant.spine(part).windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let (Some(from), Some(to)) = (lens.see(a.position), lens.see(b.position)) else {
                    continue;
                };
                let way = to - from;
                let off = p - from;
                let square = (way.x * way.x + way.y * way.y).max(1e-6);
                let t = ((off.x * way.x + off.y * way.y) / square).clamp(0., 1.);
                let place = a.position.lerp(b.position, t);
                let radius = a.radius + (b.radius - a.radius) * t;
                let far = lens.depth(place);
                let wide = radius * lens.pixels(far);
                let gap = apart(from + way * t, p) - wide;
                if own.as_ref().is_none_or(|o| gap < o.0) {
                    let wood = Wood {
                        limb,
                        place,
                        radius,
                    };
                    own = Some((gap, far, wood));
                }
            }
            if let Some((gap, far, wood)) = own.filter(|o| o.0 <= reach) {
                let score = (gap.max(0.), far);
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, wood));
                }
            }
        }
        best.map(|b| b.1)
    }
    /// The wood that a limb grows on, if the pointer is over it.
    fn below(&self, lens: &Lens, p: Point, limb: usize) -> Option<Wood> {
        let all: Vec<_> = match self.limbs[limb].on {
            Some(on) => self
                .skeleton
                .limbs()
                .skip(usize::from(on))
                .take(1)
                .collect(),
            None => self.skeleton.hosts().collect(),
        };
        self.wood(lens, p, all.into_iter().map(|part| (None, part)), 24.)
    }
    /// Changes the limbs in a model, after taking over those that grew by chance.
    fn change(&self, model: &mut Model, change: impl FnOnce(&mut Model)) -> Result<(), ModelError> {
        if let Some(g) = model.generator_mut(self.id)
            && g.drawn.is_empty()
        {
            g.drawn.clone_from(&self.limbs);
            // Those that it repeated are among them.
            g.set_number("repeat", 0.);
        }
        change(model);
        for g in model.generators() {
            Limb::check(&g.drawn).map_err(ModelError::Hierarchy)?;
        }
        Ok(())
    }
    /// Adds a limb along a path in metres. Returns its place.
    fn add(&self, model: &mut Model, line: &[Vec3], on: Option<Wood>) -> Result<usize, ModelError> {
        if self.limbs.len() >= MAX_LIMBS {
            return Err(ModelError::Hierarchy("there are too many drawn limbs"));
        }
        let points = shaped(line, on.map(|w| w.radius));
        let points = points
            .iter()
            .map(|p| (Vec4::from(*p) / self.scale).to_array());
        let taken = self.limbs.iter().filter_map(|l| l.number);
        let number = taken.map(|n| n + 1).max().unwrap_or(0).max(NEW);
        let limb = Limb {
            on: on.and_then(|w| w.limb).map(|i| i as u16),
            number: Some(number),
            points: points.collect(),
        };
        self.change(model, |m| {
            if let Some(g) = m.generator_mut(self.id) {
                g.drawn.push(limb);
            }
        })?;
        Ok(self.limbs.len())
    }
    /// Bends a limb by one of its points, and moves what grows on it. With `alone`, the other
    /// points stay.
    fn drag(
        &self,
        model: &mut Model,
        (limb, i): (usize, usize),
        to: Vec3,
        alone: bool,
    ) -> Result<(), ModelError> {
        let mut points = self.limbs[limb].points.clone();
        let by = to / self.scale - Vec4::from(points[i]).truncate();
        let mut far = vec![0.];
        for w in points.windows(2) {
            let step = Vec4::from(w[0]).truncate();
            let step = step.distance(Vec4::from(w[1]).truncate());
            far.push(far[far.len() - 1] + step);
        }
        let shares = pulled(&far, i);
        for (k, p) in points.iter_mut().enumerate() {
            let share = if alone {
                f32::from(u8::from(k == i))
            } else {
                shares[k]
            };
            *p = (Vec4::from(*p) + (by * share).extend(0.)).to_array();
        }
        self.change(model, |m| bend(m, self.id, limb, points))
    }
}

/// How much each point goes along when `i` is dragged, from their places along the limb. It
/// bends there, and both ends stay. Its base takes the whole limb along, and its tip bends most
/// of it.
fn pulled(far: &[f32], i: usize) -> Vec<f32> {
    let (here, last) = (far[i], far.len() - 1);
    let length = far[last];
    let reach = length * if i == last { 0.7 } else { 0.25 };
    let share = |&place: &f32| {
        let room = if place < here { here } else { length - here };
        let t = ((place - here).abs() / reach.min(room).max(1e-6)).min(1.);
        1. - t * t * (3. - 2. * t)
    };
    match i {
        0 => vec![1.; far.len()],
        _ => far.iter().map(share).collect(),
    }
}

/// A path of a hand as a limb: without its trembling, and thinner towards the tip. `on` is the
/// radius of what it grows on.
fn shaped(line: &[Vec3], on: Option<f32>) -> Vec<[f32; 4]> {
    let mut line = line.to_vec();
    for _ in 0..3 {
        let old = line.clone();
        for i in 1..line.len().saturating_sub(1) {
            line[i] = (old[i - 1] + old[i] * 2. + old[i + 1]) * 0.25;
        }
    }
    let steps: Vec<f32> = line.windows(2).map(|w| w[0].distance(w[1])).collect();
    let length = steps.iter().sum::<f32>().max(1e-3);
    let own = length * 0.045;
    let thick = on.map_or(own, |r| own.min(r * 0.7)).max(0.003);
    let mut far = 0.;
    let points = line.iter().enumerate().map(|(i, p)| {
        if i > 0 {
            far += steps[i - 1];
        }
        let left = (1. - far / length).max(0.);
        p.extend((thick * left.powf(0.85)).max(0.001)).to_array()
    });
    let few = thinned(&points.collect::<Vec<_>>(), length * 0.012);
    // Straight ones need hardly any points, but someone may want to bend them.
    let mut out = vec![few[0]];
    for i in 0..few.len() - 1 {
        let [a, b] = [few[i], few[i + 1]].map(|p| Vec4::from(p).truncate());
        let parts = (a.distance(b) / (length * 0.22)).ceil().max(1.) as usize;
        out.extend((1..parts).map(|k| on_path(&few, (i, k as f32 / parts as f32))));
        out.push(few[i + 1]);
    }
    out
}

/// Whether something green, or in blossom, grows on what a generator makes.
fn has_leaves(model: &Model, id: GeneratorId) -> bool {
    model.generators().iter().any(|g| {
        let thin = matches!(
            g.kind,
            Kind::Leaf | Kind::Frond | Kind::Blob | Kind::Canopy | Kind::Reference | Kind::Mesh
        );
        thin && !g.hidden && model.is_within(g.id, id)
    })
}
/// The generator on another one that a new limb should belong to, so that leaves grow on it:
/// boughs on a trunk, and drawn limbs on anything, as they do not grow by chance.
fn bearer(model: &Model, id: GeneratorId) -> Option<GeneratorId> {
    let own = model.generator(id)?;
    let trunk = own.parent.and_then(|p| model.generator(p))?.kind == Kind::Tree;
    let mut all = model.generators().iter();
    let next = all.find(|g| {
        g.parent == Some(id)
            && g.kind == Kind::Branch
            && !g.hidden
            && (trunk || !g.drawn.is_empty())
            && has_leaves(model, g.id)
    })?;
    trace(model, next.id).is_ok().then_some(next.id)
}

/// What a held button does.
#[derive(Clone)]
enum Drag {
    /// It is not known yet whether this is a click.
    Wait(Point, Option<Wood>),
    /// From some wood or the ground, and whether it stays with the selected generator.
    Line(Option<Wood>, bool),
    Point((usize, usize), Rc<Model>),
}

/// The pointer while it draws.
#[derive(Default)]
pub struct Hand {
    drag: Option<Drag>,
}
impl Hand {
    /// Whether the event was for drawing. All others move the camera.
    pub fn input(
        &mut self,
        (document, options): (Document, Options),
        cx: &mut EventCx<'_>,
        event: &Event,
    ) -> bool {
        let s = options.strokes;
        if !s.on.get_untracked() {
            self.drop(s);
            return false;
        }
        let eye = untrack(|| options.eye(document));
        let lens = Lens::new(eye, cx.rect());
        let model = document.model.get_untracked();
        let id = untrack(|| document.selected());
        let picked = untrack(|| s.picked(document));
        match event {
            Event::PointerDown {
                position,
                button: PointerButton::Primary,
                clicks,
            } if !cx.modifiers().shift => {
                // The view stays, although it would follow the plant as that gets larger.
                options.eye.set_if_changed(Some(eye));
                let Pad::Ready(board) = &*Pad::kept(&model, id) else {
                    return false;
                };
                let hit = board.hit(&lens, *position, picked.map(|p| p.0));
                match hit {
                    Some(Hit::Point(limb, i)) => {
                        s.pick(document, Some((limb, Some(i))));
                        self.drag = Some(Drag::Point((limb, i), model));
                    }
                    Some(Hit::Wood(Wood {
                        limb: Some(limb),
                        place,
                        ..
                    })) if *clicks == 2 && picked.is_some_and(|p| p.0 == limb) => {
                        split(document, s, board, limb, place);
                    }
                    Some(Hit::Wood(wood)) => {
                        self.drag = Some(Drag::Wait(*position, Some(wood)));
                    }
                    None if board.ground && (board.limbs.is_empty() || cx.modifiers().alt) => {
                        self.drag = Some(Drag::Wait(*position, None));
                    }
                    None => {
                        s.pick(document, None);
                        return false;
                    }
                }
                cx.set_cursor(CursorIcon::Crosshair);
                true
            }
            Event::PointerMove { position } => self.moved((document, s), &lens, cx, *position),
            Event::PointerUp {
                button: PointerButton::Primary,
                ..
            } => self.released(document, s),
            Event::WindowFocusLost | Event::FocusOut => {
                self.drop(s);
                false
            }
            Event::Key(k) if k.pressed && !cx.modifiers().command() => match &k.key {
                Key::Named(NamedKey::Escape) => {
                    if self.drag.is_some() {
                        self.drop(s);
                    } else if picked.is_some() {
                        s.pick(document, None);
                    } else {
                        s.on.set(false);
                    }
                    true
                }
                Key::Named(NamedKey::Delete | NamedKey::Backspace) => {
                    remove(document, s);
                    true
                }
                Key::Character(c) if c == "+" || c == "=" => {
                    thicken(document, s, THICKER);
                    true
                }
                Key::Character(c) if c == "-" => {
                    thicken(document, s, 1. / THICKER);
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }
    /// Forgets what was begun.
    fn drop(&mut self, s: Strokes) {
        if self.drag.take().is_some() {
            s.line.set(Rc::default());
            s.draft.set(None);
        }
    }
    fn moved(
        &mut self,
        (document, s): (Document, Strokes),
        lens: &Lens,
        cx: &mut EventCx<'_>,
        p: Point,
    ) -> bool {
        let id = untrack(|| document.selected());
        let model = document.model.get_untracked();
        match self.drag.clone() {
            None => {
                // Not while the camera turns.
                if let Pad::Ready(board) = &*Pad::kept(&model, id) {
                    let picked = untrack(|| s.picked(document)).map(|p| p.0);
                    let hit = board.hit(lens, p, picked);
                    let (limb, cursor) = match hit {
                        Some(Hit::Point(limb, _)) => (Some(limb), CursorIcon::Move),
                        Some(Hit::Wood(w)) => (w.limb, CursorIcon::Crosshair),
                        None => (None, CursorIcon::Default),
                    };
                    s.hovered.set_if_changed(limb);
                    cx.set_cursor(cursor);
                }
                return false;
            }
            Some(Drag::Wait(from, on)) => {
                if apart(from, p) < STILL {
                    return true;
                }
                let first = on.map_or_else(|| lens.ground(from, 0.), |w| Some(w.place));
                let Some(first) = first else {
                    return true;
                };
                s.line.set(Rc::new(vec![first]));
                self.drag = Some(Drag::Line(on, cx.modifiers().alt));
                self.moved((document, s), lens, cx, p);
            }
            Some(Drag::Line(..)) => {
                let line = s.line.get_untracked();
                let far = |q: Vec3| lens.see(q).is_none_or(|q| apart(q, p) >= STILL);
                if let (Some(first), Some(last)) = (line.first(), line.last())
                    && far(*last)
                    && let Some(next) = lens.beside(p, *first)
                {
                    let mut line = (*line).clone();
                    line.push(next);
                    s.line.set(Rc::new(line));
                }
            }
            Some(Drag::Point((limb, i), before)) => {
                let Pad::Ready(board) = &*Pad::kept(&before, id) else {
                    return true;
                };
                if limb >= board.limbs.len() {
                    return true;
                }
                let old = board.point(limb, i);
                // The base of a limb slides along the wood, and that of a trunk on the ground.
                let from_ground = board.ground && board.limbs[limb].on.is_none();
                let to = match i {
                    0 if from_ground => lens.ground(p, old.y),
                    0 => board.below(lens, p, limb).map(|w| w.place),
                    _ => None,
                };
                let to = to.or_else(|| (i > 0).then(|| lens.beside(p, old)).flatten());
                let mut model = (*before).clone();
                if let Some(to) = to
                    && board
                        .drag(&mut model, (limb, i), to, cx.modifiers().alt)
                        .is_ok()
                {
                    s.draft.set(Some(Rc::new(model)));
                }
            }
        }
        cx.set_cursor(CursorIcon::Crosshair);
        true
    }
    fn released(&mut self, document: Document, s: Strokes) -> bool {
        let model = document.model.get_untracked();
        let Some(drag) = self.drag.clone() else {
            return false;
        };
        let (line, draft) = (s.line.get_untracked(), s.draft.get_untracked());
        match drag {
            Drag::Wait(_, on) => {
                let limb = on.and_then(|w| w.limb);
                s.pick(document, limb.map(|l| (l, None)));
            }
            Drag::Line(on, stays) => {
                let own = untrack(|| document.selected());
                let next = own.filter(|_| on.is_some() && !stays);
                let next = next.and_then(|id| bearer(&model, id));
                // What the selected generator made is what the next one grows on.
                let on = on.map(|w| Wood {
                    limb: w.limb.filter(|_| next.is_none()),
                    ..w
                });
                let id = next.or(own);
                if let (true, Pad::Ready(board)) = (line.len() > 2, &*Pad::kept(&model, id)) {
                    let mut added = None;
                    document.step(|m| {
                        added = Some(board.add(m, &line, on)?);
                        Ok(())
                    });
                    if let Some(limb) = added {
                        if own != Some(board.id) {
                            document.select(board.id);
                        }
                        s.pick(document, Some((limb, None)));
                        if !has_leaves(&model, board.id) {
                            let text = "Nothing grows on this limb yet. Click Twigs in the library, and then Leaves";
                            document.note.set(Some((false, text.into())));
                        }
                    }
                }
            }
            Drag::Point(..) => {
                if let Some(draft) = draft {
                    document.step(|m| {
                        m.clone_from(&draft);
                        Ok(())
                    });
                }
            }
        }
        self.drop(s);
        true
    }
}

/// By how much a limb gets thicker with one press.
pub const THICKER: f32 = 1.15;

/// Changes the chosen limb as one step to undo.
fn edit(
    document: Document,
    s: Strokes,
    change: impl FnOnce(&Board, &mut Model, usize, Option<usize>),
) {
    let model = document.model.get_untracked();
    let id = untrack(|| document.selected());
    if let (Some((limb, point)), Pad::Ready(board)) =
        (untrack(|| s.picked(document)), &*Pad::kept(&model, id))
        && limb < board.limbs.len()
    {
        document.step(|m| board.change(m, |m| change(board, m, limb, point)));
    }
}
/// Makes the chosen point thicker, or the whole limb if there is none.
pub fn thicken(document: Document, s: Strokes, by: f32) {
    edit(document, s, |board, m, limb, point| {
        if let Some(g) = m.generator_mut(board.id) {
            for (i, p) in g.drawn[limb].points.iter_mut().enumerate() {
                if point.is_none_or(|at| at == i) {
                    p[3] = (p[3] * by).clamp(1e-3, 10.);
                }
            }
        }
    });
}
/// Takes the chosen point away, or the whole limb with all on it.
pub fn remove(document: Document, s: Strokes) {
    let mut left = untrack(|| s.picked(document)).map(|p| (p.0, None));
    edit(document, s, |board, m, limb, point| {
        let Some(g) = m.generator_mut(board.id) else {
            return;
        };
        let points = &mut g.drawn[limb].points;
        match point {
            // The base is where it grows.
            Some(i) if i > 0 && points.len() > 2 => {
                points.remove(i);
            }
            _ => {
                Limb::remove(&mut g.drawn, limb);
                left = None;
            }
        }
    });
    s.pick(document, left);
}
/// Adds a point to a limb where it was clicked.
fn split(document: Document, s: Strokes, board: &Board, limb: usize, place: Vec3) {
    let points = &board.limbs[limb].points;
    let (i, t) = closest(points, place / board.scale);
    if !(0.05..=0.95).contains(&t) {
        return;
    }
    let point = on_path(points, (i, t));
    edit(document, s, |board, m, limb, _| {
        if let Some(g) = m.generator_mut(board.id) {
            g.drawn[limb].points.insert(i + 1, point);
        }
    });
    s.pick(document, Some((limb, Some(i + 1))));
}

/// What to do next, for the line at the bottom.
pub fn hint(document: Document, s: Strokes) -> String {
    match &*Pad::now(document, s) {
        Pad::Other => "Select a generator of branches to draw, such as a trunk or boughs".into(),
        Pad::Crowded(n) => {
            format!("{n} branches are too many to draw. Select what they grow on, or fewer of them")
        }
        Pad::Ready(board) => match s.picked(document) {
            _ if board.limbs.is_empty() && board.ground => {
                "Drag upwards from the ground to draw a trunk".into()
            }
            Some((_, Some(_))) => {
                "Drag the point to bend the limb, with Alt only the point  ·  + and − change its thickness  ·  Delete removes it"
                    .into()
            }
            Some(_) => {
                "Drag a point to bend the limb  ·  Double-click adds a point  ·  Drag from the wood for a new limb"
                    .into()
            }
            None => "Drag from the wood to draw a limb  ·  Click a limb to bend it  ·  Drag beside the plant to turn it".into(),
        },
    }
}

/// The limbs over the plant, with the points of the chosen one.
pub fn overlay(document: Document, options: Options) -> Element {
    Paint::with(move |pen| {
        let s = options.strokes;
        if !s.on.get() {
            return;
        }
        let r = pen.rect();
        let lens = Lens::new(options.eye(document), r);
        let (calm, lit) = (pen.tones.accent_text, pen.tones.selection);
        let dark = Color::BLACK.with_alpha(0.65);
        let (hovered, picked) = (s.hovered.get(), s.picked(document));
        let pad = Pad::now(document, s);
        let list = pen.cx.list();
        list.push_clip(r);
        let path = |all: &mut dyn Iterator<Item = Vec3>| -> Vec<Point> {
            all.filter_map(|p| lens.see(p)).collect()
        };
        if let Pad::Ready(board) = &*pad {
            let line = |part: &Part| {
                let spine = board.skeleton.plant.spine(part);
                path(&mut spine.iter().map(|p| p.position))
            };
            for (i, part) in board.skeleton.limbs().enumerate() {
                let line = line(part);
                if picked.is_some_and(|p| p.0 == i) {
                    list.polyline(&line, 4.5, dark);
                    list.polyline(&line, 2.5, lit);
                } else if hovered == Some(i) {
                    list.polyline(&line, 2.5, calm);
                } else {
                    list.polyline(&line, 1.25, calm.with_alpha(0.6));
                }
            }
        }
        let line = s.line.get();
        if !line.is_empty() {
            let line = path(&mut line.iter().copied());
            list.polyline(&line, 5., dark);
            list.polyline(&line, 3., lit);
        }
        list.pop_clip();
        if let (Pad::Ready(board), Some((limb, point))) = (&*pad, picked)
            && limb < board.limbs.len()
        {
            for i in 0..board.limbs[limb].points.len() {
                let at = lens.see(board.point(limb, i)).filter(|p| r.contains(*p));
                if let Some(p) = at {
                    let chosen = point == Some(i);
                    let size = if chosen { 5.5 } else { 4. };
                    pen.dot(p.x, p.y, size + 1.5, dark);
                    let fill = if chosen { lit } else { Color::WHITE };
                    pen.dot(p.x, p.y, size, fill);
                }
            }
        }
    })
}

/// Begins or ends drawing.
pub fn toggle(options: Options) {
    let s = options.strokes;
    batch(|| {
        s.on.update(|on| *on = !*on);
        s.picked.set_if_changed(None);
        s.hovered.set_if_changed(None);
    });
}

#[cfg(test)]
mod tests {
    use super::super::viewer::Eye;
    use super::*;
    use astra::Rect;
    use tree_model::examples::EXAMPLES;

    fn oak() -> (Model, GeneratorId, GeneratorId) {
        let m = (EXAMPLES[0].model)();
        let id = |name| m.generators().iter().find(|g| g.name == name).unwrap().id;
        let (trunk, boughs) = (id("Trunk"), id("Boughs"));
        (m, trunk, boughs)
    }
    fn board(m: &Model, id: GeneratorId) -> Board {
        match Pad::of(m, Some(id)) {
            Pad::Ready(board) => board,
            _ => panic!("these can be drawn"),
        }
    }
    fn lens(m: &Model) -> Lens {
        let high = board(m, m.generators()[1].id);
        let top = high.skeleton.plant.points.last().unwrap().position.y;
        let eye = Eye::framing([[-4., 0., -4.], [4., top, 4.]]);
        Lens::new(eye, Rect::from_xywh(10., 20., 900., 600.))
    }

    #[test]
    fn a_stroke_becomes_a_limb_and_the_others_stay() {
        let (mut m, _, boughs) = oak();
        let b = board(&m, boughs);
        let lens = lens(&m);
        let trunk = b.skeleton.hosts().next().unwrap();
        let base = b.skeleton.plant.sample(trunk, 0.5).unwrap();
        let from = lens.see(base.position).unwrap();
        let on = b.wood(&lens, from, b.skeleton.hosts().map(|p| (None, p)), REACH);
        let on = on.unwrap();
        assert!(on.place.distance(base.position) < 0.05);
        let line: Vec<Vec3> = (0..40)
            .map(|i| {
                let p = Point::new(from.x + i as f32 * 5., from.y - i as f32 * 3.);
                lens.beside(p, on.place).unwrap()
            })
            .collect();
        let before = b.limbs.len();
        assert_eq!(b.add(&mut m, &line, Some(on)).unwrap(), before);
        let after = board(&m, boughs);
        assert_eq!(after.limbs.len(), before + 1);
        assert_eq!(after.limbs[..before], b.limbs[..]);
        let new = &after.limbs[before];
        let points = new.points.len();
        assert!((5..9).contains(&points), "{points} for a straight line");
        assert!(new.points[0][3] < on.radius);
        // It is where it was drawn.
        let tip = after.point(before, new.points.len() - 1);
        assert!(apart(lens.see(tip).unwrap(), lens.see(line[39]).unwrap()) < 1.);
        assert!(matches!(
            after.hit(&lens, lens.see(tip).unwrap(), None),
            Some(Hit::Wood(Wood { limb: Some(i), .. })) if i == before
        ));
    }

    #[test]
    fn crowds_cannot_be_drawn() {
        let (m, ..) = oak();
        let id = |name| m.generators().iter().find(|g| g.name == name).unwrap().id;
        assert!(matches!(Pad::of(&m, Some(id("Shoots"))), Pad::Crowded(n) if n > MAX_LIMBS));
        assert!(matches!(Pad::of(&m, Some(m.root())), Pad::Other));
        assert!(matches!(Pad::of(&m, None), Pad::Other));
    }

    #[test]
    fn limbs_can_be_bent_thickened_and_removed() {
        let (m, trunk, boughs) = oak();
        let d = Document::new(m);
        let s = Strokes::new();
        s.on.set(true);
        d.select(trunk);
        let count = |id| d.model.with(|m| m.generator(id).unwrap().drawn.len());
        s.pick(d, Some((0, None)));
        thicken(d, s, 2.);
        assert_eq!(count(trunk), 1);
        assert!(s.picked(d).is_some());
        d.select(boughs);
        assert!(s.picked(d).is_none(), "it belongs to the trunk");
        let b = board(&d.model.get(), boughs);
        let all = b.limbs.len();
        s.pick(d, Some((1, Some(1))));
        remove(d, s);
        assert_eq!((count(boughs), s.picked(d)), (all, Some((1, None))));
        remove(d, s);
        assert_eq!((count(boughs), s.picked(d)), (all - 1, None));
        // Everything is one step each.
        for _ in 0..3 {
            d.apply(astra::nodegraph::Edit::Undo);
        }
        assert!(!d.can_undo() && count(trunk) == 0);
    }

    /// A limb on the trunk belongs to the boughs, or it would stay bare.
    #[test]
    fn limbs_go_where_leaves_grow() {
        for (name, from, to) in [
            ("Sakura", "Trunk", Some("Limbs")),
            ("Sakura", "Limbs", None),
            ("Oak", "Trunk", Some("Boughs")),
            ("Oak", "Boughs", None),
            ("Ivy trunk", "Roots", None),
        ] {
            let m = (EXAMPLES.iter().find(|e| e.name == name).unwrap().model)();
            let id = |name| m.generators().iter().find(|g| g.name == name).unwrap().id;
            assert_eq!(bearer(&m, id(from)), to.map(id), "{name}: {from}");
        }
    }

    #[test]
    fn a_limb_bends_where_it_is_pulled() {
        let far = [0., 1., 2., 2.2, 3., 4.];
        let middle = pulled(&far, 2);
        assert_eq!((middle[0], middle[2], middle[5]), (0., 1., 0.));
        assert!(middle[3] > 0.8, "close ones go along, or there is a kink");
        assert_eq!((middle[1], middle[4]), (0., 0.));
        // Even right beside the tip, that stays.
        assert_eq!(pulled(&[0., 1., 3.9, 4.], 2)[3], 0.);
        let tip = pulled(&far, 5);
        assert!(tip[0] == 0. && tip[4] > tip[3] && tip[3] > tip[2] && tip[5] == 1.);
        assert_eq!(pulled(&far, 0), [1.; 6]);
    }

    /// From the pointer to the model, without a window.
    #[test]
    fn the_pointer_draws_bends_and_turns() {
        use astra::ui::{InputEvent, Ui};
        use astra::{Size, text::FontSystem};
        let d = Document::new(Model::new("Empty"));
        let trunk = tree_model::presets::PRESETS
            .iter()
            .position(|p| p.name == "Trunk");
        d.add(trunk.unwrap(), None);
        let id = d.selected().unwrap();
        let options = Options::new();
        let eye = Eye::framing([[-2., 0., -2.], [2., 6., 2.]]);
        options.eye.set(Some(eye));
        let mut ui = Ui::new(FontSystem::new(), super::super::viewer::viewer(d, options));
        let size = Size::new(900., 600.);
        ui.set_size(size);
        ui.frame(std::time::Duration::ZERO);
        let lens = Lens::new(eye, Rect::from_xywh(0., 0., size.width, size.height));
        let mut drag = |from: Vec3, to: Vec3| {
            let button = |pressed| InputEvent::PointerButton {
                button: PointerButton::Primary,
                pressed,
            };
            let [a, b] = [from, to].map(|p| lens.see(p).unwrap());
            ui.handle_input(InputEvent::PointerMove(a));
            ui.handle_input(button(true));
            for i in 1..=20 {
                ui.handle_input(InputEvent::PointerMove(a + (b - a) * (i as f32 / 20.)));
            }
            ui.handle_input(button(false));
            ui.frame(std::time::Duration::ZERO);
        };
        let limbs = || d.model.with(|m| m.generator(id).unwrap().drawn.clone());
        let end = |l: &Limb| Vec4::from(l.points[l.points.len() - 1]).truncate();
        // Without the mode, the plant turns.
        drag(Vec3::Y, Vec3::Y * 3.);
        assert!(limbs().is_empty() && options.eye.get() != Some(eye));
        options.eye.set(Some(eye));
        let s = options.strokes;
        s.on.set(true);
        // From the middle of the trunk that grew by chance, which is taken over.
        let place = |t| {
            let b = board(&d.model.get(), id);
            let part = b.skeleton.limbs().next().unwrap();
            b.skeleton.plant.sample(part, t).unwrap().position
        };
        let to = place(0.5) + eye.axes()[0] * 1.5 + eye.axes()[1] * 0.5;
        drag(place(0.5), to);
        let two = limbs();
        assert_eq!((two.len(), two[1].on), (2, Some(0)));
        assert!(end(&two[1]).distance(to) < 0.1);
        assert_eq!(s.picked(d), Some((1, None)));
        // Its tip follows the pointer.
        let higher = to + eye.axes()[1] * 0.6;
        drag(end(&two[1]), higher);
        assert!(end(&limbs()[1]).distance(higher) < 0.1);
        assert_eq!(limbs()[0], two[0]);
        assert_eq!(limbs()[1].points[0], two[1].points[0]);
        // Beside the plant the pointer turns it.
        assert_eq!(options.eye.get(), Some(eye));
        drag(eye.axes()[0] * -2.5 + Vec3::Y * 3., Vec3::Y * 3.);
        assert!(options.eye.get() != Some(eye));
        assert_eq!((limbs().len(), s.picked(d)), (2, None));
        // One step for each stroke.
        d.apply(astra::nodegraph::Edit::Undo);
        assert_eq!(limbs(), two);
        d.apply(astra::nodegraph::Edit::Undo);
        assert!(limbs().is_empty());
    }
}
