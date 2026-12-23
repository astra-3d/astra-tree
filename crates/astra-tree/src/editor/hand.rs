//! The tools that change limbs with the pointer, over the plant in the viewport.
use super::brush::{Brush, COMES, GOES, Mode, Stroke};
use super::document::Document;
use super::icons;
use super::parts::Paint;
use super::stamp::{self, Stamps};
use super::strokes::{
    Board, Change, Pad, Picks, Wood, anywhere, bearer, has_leaves, single, whole,
};
use super::viewer::{Lens, Options, apart};
use astra::reactive::{Signal, batch, signal, untrack};
use astra::ui::{Element, Event, EventCx, KeyEvent};
use astra::widgets::Icon;
use astra::{Color, CursorIcon, Key, Modifiers, NamedKey, Point, PointerButton, Rect};
use glam::Vec3;
use std::f32::consts::PI;
use std::rc::Rc;
use tree_model::{Model, ModelError};

/// How far the pointer moves before a click is a drag, in pixels.
const STILL: f32 = 4.;
/// By how much a limb gets thicker with one press.
pub const THICKER: f32 = 1.15;
/// With Shift, limbs turn in steps of this.
const NOTCH: f32 = PI / 12.;

/// What the first button of the pointer does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    View,
    Select,
    Lasso,
    Draw,
    Turn,
    Twist,
    Size,
    Thick,
    Cut,
    Brush,
    Stamp,
}
impl Tool {
    pub const ALL: [Self; 11] = [
        Self::View,
        Self::Select,
        Self::Lasso,
        Self::Draw,
        Self::Turn,
        Self::Twist,
        Self::Size,
        Self::Thick,
        Self::Cut,
        Self::Brush,
        Self::Stamp,
    ];
    /// Its name with its key.
    pub fn name(self) -> &'static str {
        match self {
            Self::View => "Turn the view (H)",
            Self::Select => "Select and move (V)",
            Self::Lasso => "Lasso (L)",
            Self::Draw => "Draw limbs (P)",
            Self::Turn => "Rotate (R)",
            Self::Twist => "Turn around itself (W)",
            Self::Size => "Longer or shorter (S)",
            Self::Thick => "Thickness (T)",
            Self::Cut => "Cut (C)",
            Self::Brush => "Brush for twigs and leaves (B)",
            Self::Stamp => "Stamp on bark (K)",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Self::View => "h",
            Self::Select => "v",
            Self::Lasso => "l",
            Self::Draw => "p",
            Self::Turn => "r",
            Self::Twist => "w",
            Self::Size => "s",
            Self::Thick => "t",
            Self::Cut => "c",
            Self::Brush => "b",
            Self::Stamp => "k",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Self::View => icons::ORBIT,
            Self::Select => icons::SELECT,
            Self::Lasso => icons::LASSO,
            Self::Draw => icons::PENCIL,
            Self::Turn => icons::ROTATE,
            Self::Twist => icons::TWIST,
            Self::Size => icons::STRETCH,
            Self::Thick => icons::THICKNESS,
            Self::Cut => icons::SCISSORS,
            Self::Brush => icons::BRUSH,
            Self::Stamp => icons::STAMP,
        }
    }
    /// Whether the points of limbs are shown that are not chosen, to choose among them.
    fn shows(self, board: &Board) -> bool {
        !matches!(
            self,
            Self::View | Self::Draw | Self::Cut | Self::Brush | Self::Stamp
        ) && !board.is_crowded()
    }
}

/// What the tools have done so far.
#[derive(Clone, Copy)]
pub struct Tools {
    pub tool: Signal<Tool>,
    /// How far around a point a limb bends, in percent of its length.
    pub reach: Signal<f64>,
    /// How the brush is set.
    pub brush: Brush,
    /// How stamps are set.
    pub stamps: Stamps,
    /// What is chosen, of the limbs of a generator.
    picks: Signal<Option<(tree_model::GeneratorId, Picks)>>,
    /// The limb under the pointer.
    hovered: Signal<Option<usize>>,
    /// The path that is being drawn, in metres.
    line: Signal<Rc<Vec<Vec3>>>,
    /// The line around what is being chosen, in pixels.
    region: Signal<Rc<Vec<Point>>>,
    /// The model with the changes of a drag that goes on.
    pub draft: Signal<Option<Rc<Model>>>,
    /// What to say beside the pointer.
    gauge: Signal<Option<(Point, String)>>,
}
impl Tools {
    pub fn new() -> Self {
        Self {
            tool: signal(Tool::View),
            reach: signal(25.),
            brush: Brush::new(),
            stamps: Stamps::new(),
            picks: signal(None),
            hovered: signal(None),
            line: signal(Rc::default()),
            region: signal(Rc::default()),
            draft: signal(None),
            gauge: signal(None),
        }
    }
    /// Whether limbs are being changed.
    pub fn on(self) -> bool {
        self.tool.get() != Tool::View
    }
    pub fn take(self, tool: Tool) {
        batch(|| {
            self.tool.set_if_changed(tool);
            self.hovered.set_if_changed(None);
            self.brush.at.set_if_changed(None);
            self.stamps.at.set_if_changed(None);
            self.stamps.chosen.set_if_changed(None);
            if matches!(tool, Tool::View | Tool::Brush | Tool::Stamp) {
                self.picks.set_if_changed(None);
            }
        });
    }
    /// As it is now, with what is being dragged.
    fn pad(self, document: Document) -> Rc<Pad> {
        let model = self.draft.get().unwrap_or_else(|| document.model.get());
        Pad::kept(&model, document.selected())
    }
    /// What is chosen on the selected generator, as long as it is there.
    pub fn picks(self, document: Document) -> Picks {
        if !self.on() {
            return Picks::new();
        }
        let id = document.selected();
        let Some((_, picks)) = self.picks.get().filter(|p| id == Some(p.0)) else {
            return Picks::new();
        };
        match &*self.pad(document) {
            Pad::Ready(board) => board.valid(&picks),
            _ => Picks::new(),
        }
    }
    fn pick(self, document: Document, picks: Picks) {
        let id = untrack(|| document.selected());
        let picks = id.filter(|_| !picks.is_empty()).map(|id| (id, picks));
        self.picks.set_if_changed(picks);
    }
}

/// What a dragged pointer changes.
#[derive(Clone, Copy)]
enum How {
    /// From this place on, and whether it slides on the ground.
    Move(Vec3, bool),
    /// Around this point of the picture.
    Turn(Point),
    Twist,
    Size(Point),
    Thick,
}
/// A change that goes on.
#[derive(Clone)]
struct Work {
    before: Rc<Model>,
    picks: Picks,
    how: How,
    from: Point,
    last: Point,
    /// By how much it has turned.
    turned: f32,
    /// The point that was pressed. It is chosen alone if this was only a click.
    hit: Option<(usize, usize)>,
}
/// What a held button does.
#[derive(Clone)]
enum Drag {
    /// It is not known yet whether this is a click or a stroke.
    Wait(Point, Option<Wood>),
    /// From some wood or the ground, and whether it stays with the selected generator.
    Line(Option<Wood>, bool),
    /// A click, or the beginning of a rectangle or a move.
    Press(Point, Option<Wood>),
    /// A line around points, and whether it is a rectangle.
    Region(Point, bool),
    Work(Box<Work>),
    Paint(Box<Stroke>),
    /// A stamp that was pressed there, and whether it has moved.
    Stamp(Point, bool),
}

/// The pointer while it holds a tool.
#[derive(Default)]
pub struct Hand {
    drag: Option<Drag>,
}
impl Hand {
    /// Whether the event was for the tool. All others move the camera.
    pub fn input(
        &mut self,
        (document, options): (Document, Options),
        cx: &mut EventCx<'_>,
        event: &Event,
    ) -> bool {
        let t = options.tools;
        if !untrack(|| t.on()) {
            self.drop(t);
            return false;
        }
        let eye = untrack(|| options.eye(document));
        let lens = Lens::new(eye, cx.rect());
        if t.tool.get_untracked() == Tool::Brush
            && let Some(used) = self.paint((document, options), &lens, cx, event)
        {
            return used;
        }
        if t.tool.get_untracked() == Tool::Stamp
            && let Some(used) = self.stamp((document, options), &lens, cx, event)
        {
            return used;
        }
        match event {
            Event::PointerDown {
                position,
                button: PointerButton::Primary,
                clicks,
            } => {
                // The view stays, although it would follow the plant as that gets larger.
                options.eye.set_if_changed(Some(eye));
                let held = cx.modifiers();
                let used = self.pressed((document, t), &lens, held, (*position, *clicks));
                if used {
                    cx.set_cursor(CursorIcon::Crosshair);
                }
                used
            }
            Event::PointerMove { position } => self.moved((document, t), &lens, cx, *position),
            Event::PointerUp {
                button: PointerButton::Primary,
                ..
            } => self.released((document, t), &lens, cx.modifiers()),
            Event::WindowFocusLost | Event::FocusOut => {
                self.drop(t);
                false
            }
            Event::Key(k) => {
                if k.pressed && k.key.is(NamedKey::Escape) && self.drag.is_some() {
                    self.drop(t);
                    return true;
                }
                // Nothing else while something is dragged, as it would be lost.
                self.drag.is_some() || key(document, t, k, cx.modifiers())
            }
            _ => false,
        }
    }
    /// Forgets what was begun.
    fn drop(&mut self, t: Tools) {
        if self.drag.take().is_some() {
            batch(|| {
                t.line.set(Rc::default());
                t.region.set(Rc::default());
                t.draft.set(None);
                t.brush.marks.set(Rc::default());
                t.gauge.set(None);
            });
        }
    }
    /// What the brush does with the pointer. All other events are for everyone.
    fn paint(
        &mut self,
        (document, options): (Document, Options),
        lens: &Lens,
        cx: &mut EventCx<'_>,
        event: &Event,
    ) -> Option<bool> {
        let t = options.tools;
        let by = (document, t);
        match event {
            Event::PointerDown {
                position,
                button: PointerButton::Primary,
                ..
            } => {
                let stroke = Stroke::begin(by, lens, *position, cx.modifiers().alt)?;
                options
                    .eye
                    .set_if_changed(Some(untrack(|| options.eye(document))));
                self.drag = Some(Drag::Paint(Box::new(stroke)));
                Some(true)
            }
            Event::PointerMove { position } => {
                t.brush.at.set_if_changed(Some(*position));
                let Some(Drag::Paint(stroke)) = &mut self.drag else {
                    return Some(false);
                };
                stroke.go(by, lens, *position);
                Some(true)
            }
            Event::PointerLeave => {
                t.brush.at.set_if_changed(None);
                Some(false)
            }
            Event::PointerDown { .. } => Some(false),
            _ => None,
        }
    }
    /// The same for stamps.
    fn stamp(
        &mut self,
        (document, options): (Document, Options),
        lens: &Lens,
        cx: &mut EventCx<'_>,
        event: &Event,
    ) -> Option<bool> {
        let t = options.tools;
        match event {
            Event::PointerDown {
                position,
                button: PointerButton::Primary,
                ..
            } => {
                let Some(spot) = stamp::under(document, lens, *position) else {
                    t.stamps.chosen.set_if_changed(None);
                    return Some(false);
                };
                let eye = untrack(|| options.eye(document));
                options.eye.set_if_changed(Some(eye));
                let holds = stamp::press((document, t), &spot, cx.modifiers().alt);
                self.drag = holds.then_some(Drag::Stamp(*position, false));
                Some(true)
            }
            Event::PointerMove { position } => {
                let spot = stamp::under(document, lens, *position);
                t.stamps.at.set_if_changed(spot);
                cx.set_cursor(if spot.is_some() {
                    CursorIcon::Crosshair
                } else {
                    CursorIcon::Default
                });
                if let Some(Drag::Stamp(from, moved)) = &mut self.drag {
                    *moved |= apart(*from, *position) >= STILL;
                    return Some(true);
                }
                Some(false)
            }
            Event::PointerLeave => {
                t.stamps.at.set_if_changed(None);
                Some(false)
            }
            Event::PointerUp {
                button: PointerButton::Primary,
                position,
                ..
            } => {
                let Some(Drag::Stamp(_, moved)) = self.drag.take() else {
                    return Some(false);
                };
                if let (true, Some(of)) = (moved, t.stamps.chosen.get_untracked())
                    && let Some(spot) = stamp::under(document, lens, *position)
                {
                    stamp::shift(document, of, &spot);
                }
                Some(true)
            }
            Event::PointerDown { .. } => Some(false),
            _ => None,
        }
    }
    fn pressed(
        &mut self,
        (document, t): (Document, Tools),
        lens: &Lens,
        held: Modifiers,
        (p, clicks): (Point, u8),
    ) -> bool {
        let model = document.model.get_untracked();
        let pad = Pad::kept(&model, untrack(|| document.selected()));
        let tool = t.tool.get_untracked();
        let Pad::Ready(board) = &*pad else {
            // The limbs of another generator may be there.
            return tool != Tool::Lasso
                && reach_for((document, t), &model, lens, p)
                && self.pressed((document, t), lens, held, (p, clicks));
        };
        let mut picks = untrack(|| t.picks(document));
        let shows = tool.shows(board);
        let has = |picks: &Picks, (l, i): (usize, usize)| {
            picks.get(&l).is_some_and(|points| points.contains(&i))
        };
        let work = |picks: Picks, how, hit| {
            Some(Drag::Work(Box::new(Work {
                before: model.clone(),
                picks,
                how,
                from: p,
                last: p,
                turned: 0.,
                hit,
            })))
        };
        // The base of a trunk slides on the ground.
        let slides = |picks: &Picks, (l, i): (usize, usize)| {
            i == 0 && board.ground && board.limbs[l].on.is_none() && picks.len() == 1
        };
        match tool {
            Tool::View | Tool::Brush | Tool::Stamp => return false,
            Tool::Draw => {
                if held.shift {
                    return false;
                }
                if let Some(hit) = board.point_at(lens, p, |l| picks.contains_key(&l)) {
                    let one = single(hit.0, hit.1);
                    let how = How::Move(board.point(hit.0, hit.1), slides(&one, hit));
                    t.pick(document, one.clone());
                    self.drag = work(one, how, None);
                    return true;
                }
                match board.wood_at(lens, p) {
                    Some(Wood {
                        limb: Some(limb),
                        place,
                        ..
                    }) if clicks == 2 && picks.contains_key(&limb) => {
                        split((document, t), board, limb, place);
                    }
                    Some(wood) => self.drag = Some(Drag::Wait(p, Some(wood))),
                    None if board.ground && (board.limbs.is_empty() || held.alt) => {
                        self.drag = Some(Drag::Wait(p, None));
                    }
                    None => {
                        if reach_for((document, t), &model, lens, p) {
                            return self.pressed((document, t), lens, held, (p, clicks));
                        }
                        t.pick(document, Picks::new());
                        return false;
                    }
                }
            }
            Tool::Select | Tool::Lasso => {
                if let Some(hit) = board.point_at(lens, p, |l| shows || picks.contains_key(&l)) {
                    if held.shift {
                        let points = picks.entry(hit.0).or_default();
                        if !points.remove(&hit.1) {
                            points.insert(hit.1);
                        } else if points.is_empty() {
                            picks.remove(&hit.0);
                        }
                        t.pick(document, picks);
                        return true;
                    }
                    if !has(&picks, hit) {
                        picks = single(hit.0, hit.1);
                        t.pick(document, picks.clone());
                    }
                    let how = How::Move(board.point(hit.0, hit.1), slides(&picks, hit));
                    self.drag = work(picks, how, Some(hit));
                    return true;
                }
                let wood = board.wood_at(lens, p);
                if let (Some(wood), 2) = (wood, clicks)
                    && let Some(limb) = wood.limb.filter(|l| picks.contains_key(l))
                {
                    split((document, t), board, limb, wood.place);
                    return true;
                }
                self.drag = Some(if tool == Tool::Lasso {
                    t.region.set(Rc::new(vec![p]));
                    Drag::Region(p, false)
                } else {
                    Drag::Press(p, wood)
                });
            }
            Tool::Turn | Tool::Twist | Tool::Size | Tool::Thick => {
                if let Some(hit) = board.point_at(lens, p, |l| shows || picks.contains_key(&l)) {
                    if !has(&picks, hit) {
                        picks = single(hit.0, hit.1);
                    }
                } else if let Some(limb) = board.wood_at(lens, p).and_then(|w| w.limb)
                    && !picks.contains_key(&limb)
                {
                    picks = whole(limb);
                }
                if picks.is_empty() {
                    return reach_for((document, t), &model, lens, p)
                        && self.pressed((document, t), lens, held, (p, clicks));
                }
                t.pick(document, picks.clone());
                let Some(pivot) = pivot(board, lens, &picks) else {
                    return true;
                };
                let how = match tool {
                    Tool::Turn => How::Turn(pivot),
                    Tool::Twist => How::Twist,
                    Tool::Size => How::Size(pivot),
                    _ => How::Thick,
                };
                self.drag = work(picks, how, None);
            }
            Tool::Cut => {
                let wood = board.wood_at(lens, p);
                let Some((limb, place)) = wood.and_then(|w| Some((w.limb?, w.place))) else {
                    return reach_for((document, t), &model, lens, p)
                        && self.pressed((document, t), lens, held, (p, clicks));
                };
                document.step(|m| board.cut(m, limb, place));
                t.pick(document, whole(limb));
            }
        }
        true
    }
    fn moved(
        &mut self,
        (document, t): (Document, Tools),
        lens: &Lens,
        cx: &mut EventCx<'_>,
        p: Point,
    ) -> bool {
        let model = document.model.get_untracked();
        let id = untrack(|| document.selected());
        match self.drag.clone() {
            None => {
                if let Pad::Ready(board) = &*Pad::kept(&model, id) {
                    hover((document, t), board, lens, cx, p);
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
                t.line.set(Rc::new(vec![first]));
                self.drag = Some(Drag::Line(on, cx.modifiers().alt));
                self.moved((document, t), lens, cx, p);
            }
            Some(Drag::Line(..)) => {
                let line = t.line.get_untracked();
                let far = |q: Vec3| lens.see(q).is_none_or(|q| apart(q, p) >= STILL);
                if let (Some(first), Some(last)) = (line.first(), line.last())
                    && far(*last)
                    && let Some(next) = lens.beside(p, *first)
                {
                    let mut line = (*line).clone();
                    line.push(next);
                    t.line.set(Rc::new(line));
                }
            }
            Some(Drag::Press(from, wood)) => {
                if apart(from, p) < STILL {
                    return true;
                }
                let limb = wood.and_then(|w| Some((w.limb?, w.place)));
                self.drag = Some(match limb.filter(|_| !cx.modifiers().shift) {
                    Some((limb, place)) => {
                        let mut picks = untrack(|| t.picks(document));
                        if !picks.contains_key(&limb) {
                            picks = whole(limb);
                            t.pick(document, picks.clone());
                        }
                        Drag::Work(Box::new(Work {
                            before: model,
                            picks,
                            how: How::Move(place, false),
                            from,
                            last: from,
                            turned: 0.,
                            hit: None,
                        }))
                    }
                    None => Drag::Region(from, true),
                });
                self.moved((document, t), lens, cx, p);
            }
            Some(Drag::Region(from, true)) => {
                let corners = [(from.x, from.y), (p.x, from.y), (p.x, p.y), (from.x, p.y)];
                let corners = corners.map(|(x, y)| Point::new(x, y));
                t.region.set(Rc::new(corners.to_vec()));
            }
            Some(Drag::Region(_, false)) => {
                let line = t.region.get_untracked();
                if line.last().is_none_or(|q| apart(*q, p) >= 3.) {
                    let mut line = (*line).clone();
                    line.push(p);
                    t.region.set(Rc::new(line));
                }
            }
            Some(Drag::Paint(_) | Drag::Stamp(..)) => return true,
            Some(Drag::Work(mut work)) => {
                if work.last == work.from && apart(work.from, p) < STILL * 0.5 {
                    return true;
                }
                if let Pad::Ready(board) = &*Pad::kept(&work.before, id) {
                    work.go((document, t), board, lens, cx.modifiers(), p);
                }
                work.last = p;
                self.drag = Some(Drag::Work(work));
            }
        }
        cx.set_cursor(CursorIcon::Crosshair);
        true
    }
    fn released(&mut self, (document, t): (Document, Tools), lens: &Lens, held: Modifiers) -> bool {
        let model = document.model.get_untracked();
        let id = untrack(|| document.selected());
        let Some(drag) = self.drag.clone() else {
            return false;
        };
        let old = untrack(|| t.picks(document));
        match drag {
            Drag::Wait(_, on) => {
                let limb = on.and_then(|w| w.limb);
                t.pick(document, limb.map(whole).unwrap_or_default());
            }
            Drag::Line(on, stays) => {
                let line = t.line.get_untracked();
                draw((document, t), &model, &line, on, stays);
            }
            Drag::Press(from, wood) => {
                let limb = wood.and_then(|w| w.limb);
                if limb.is_none() && !held.shift && reach_for((document, t), &model, lens, from) {
                    self.drop(t);
                    return true;
                }
                let mut picks = if held.shift { old } else { Picks::new() };
                if let Some(limb) = limb
                    && picks.remove(&limb).is_none()
                {
                    picks.extend(whole(limb));
                }
                t.pick(document, picks);
            }
            Drag::Region(..) => {
                if let Pad::Ready(board) = &*Pad::kept(&model, id) {
                    let found = board.inside(lens, &t.region.get_untracked());
                    t.pick(document, combined(old, found, held));
                }
            }
            Drag::Stamp(..) => {}
            Drag::Paint(_) => {
                if let Some(draft) = t.draft.get_untracked() {
                    document.step(|m| {
                        m.clone_from(&draft);
                        Ok(())
                    });
                }
            }
            Drag::Work(work) => match (t.draft.get_untracked(), work.hit) {
                (Some(draft), _) => document.step(|m| {
                    m.clone_from(&draft);
                    Ok(())
                }),
                (None, Some((limb, i))) => t.pick(document, single(limb, i)),
                _ => {}
            },
        }
        self.drop(t);
        true
    }
}
impl Work {
    /// Changes the limbs as far as the pointer is now.
    fn go(
        &mut self,
        (document, t): (Document, Tools),
        board: &Board,
        lens: &Lens,
        held: Modifiers,
        p: Point,
    ) {
        let mut say = String::new();
        let change = match self.how {
            How::Move(from, slides) => {
                let to = if slides {
                    lens.ground(p, from.y)
                } else {
                    // From where it was seen, so that nothing jumps to the pointer.
                    let start = lens.beside(self.from, from);
                    let end = lens.beside(p, from);
                    start.zip(end).map(|(a, b)| from + b - a)
                };
                let Some(to) = to else { return };
                Change::Move(to - from)
            }
            How::Turn(pivot) => {
                let angle = |q: Point| (q.y - pivot.y).atan2(q.x - pivot.x);
                if apart(p, pivot) > 6. {
                    let by = angle(p) - angle(self.last);
                    self.turned += by - (by / (2. * PI)).round() * 2. * PI;
                }
                let by = if held.shift {
                    (self.turned / NOTCH).round() * NOTCH
                } else {
                    self.turned
                };
                say = format!("{:.0}°", by.to_degrees());
                Change::Turn(lens.forward(), by)
            }
            How::Twist => {
                let by = (p.x - self.from.x) * 0.01;
                let by = if held.shift {
                    (by / NOTCH).round() * NOTCH
                } else {
                    by
                };
                say = format!("{:.0}°", by.to_degrees());
                Change::Roll(by)
            }
            How::Size(pivot) => {
                let by = apart(p, pivot) / apart(self.from, pivot).max(24.);
                let by = by.clamp(0.1, 10.);
                say = format!("{:.0} %", by * 100.);
                Change::Size(by)
            }
            How::Thick => {
                let by = ((p.x - self.from.x) / 140.).exp().clamp(0.05, 20.);
                say = format!("{:.0} %", by * 100.);
                Change::Thick(by)
            }
        };
        let reach = if held.alt {
            0.
        } else {
            t.reach.get_untracked() as f32 / 100.
        };
        let mut model = (*self.before).clone();
        if board
            .transform(&mut model, &self.picks, change, reach)
            .is_ok()
        {
            batch(|| {
                t.draft.set(Some(Rc::new(model)));
                let say = Some(say).filter(|s| !s.is_empty());
                t.gauge.set_if_changed(say.map(|s| (p, s)));
            });
        }
        debug_assert!(document.selected() == Some(board.id));
    }
}

/// Goes to the generator that has a limb under the pointer, and chooses that limb.
fn reach_for((document, t): (Document, Tools), model: &Rc<Model>, lens: &Lens, p: Point) -> bool {
    let own = untrack(|| document.selected());
    let found = anywhere(model, lens, p).filter(|f| own != Some(f.0));
    if let Some((id, limb)) = found {
        document.select(id);
        t.pick(document, whole(limb));
    }
    found.is_some()
}
/// Where limbs turn: the middle of their pivots in the picture.
fn pivot(board: &Board, lens: &Lens, picks: &Picks) -> Option<Point> {
    let all = picks.iter();
    let all = all.filter_map(|(&l, points)| lens.see(board.point(l, board.pivot(l, points))));
    let (x, y, count) = all.fold((0., 0., 0.), |s, p| (s.0 + p.x, s.1 + p.y, s.2 + 1.));
    (count > 0.).then(|| Point::new(x / count, y / count))
}
/// What is chosen after a region: with Shift also what was before, with Alt only what is not in
/// the region.
fn combined(mut old: Picks, found: Picks, held: Modifiers) -> Picks {
    if !held.shift && !held.alt {
        return found;
    }
    for (limb, points) in found {
        if held.alt {
            if let Some(left) = old.get_mut(&limb) {
                left.retain(|i| !points.contains(i));
                if left.is_empty() {
                    old.remove(&limb);
                }
            }
        } else if old.get(&limb).is_none_or(|all| !all.is_empty()) {
            old.entry(limb).or_default().extend(points);
        }
    }
    old
}
/// Shows what a click would reach.
fn hover(
    (document, t): (Document, Tools),
    board: &Board,
    lens: &Lens,
    cx: &mut EventCx<'_>,
    p: Point,
) {
    let tool = t.tool.get_untracked();
    let picks = untrack(|| t.picks(document));
    let asked = |l: usize| tool.shows(board) || tool != Tool::Cut && picks.contains_key(&l);
    let (limb, cursor) = if let Some((limb, _)) = board.point_at(lens, p, asked) {
        (Some(limb), CursorIcon::Move)
    } else {
        match board.wood_at(lens, p) {
            Some(w) if tool == Tool::Select && w.limb.is_some_and(|l| picks.contains_key(&l)) => {
                (w.limb, CursorIcon::Move)
            }
            Some(w) if tool == Tool::Select && w.limb.is_some() => (w.limb, CursorIcon::Pointer),
            Some(w) => (w.limb, CursorIcon::Crosshair),
            None if tool == Tool::Draw || tool == Tool::Cut => (None, CursorIcon::Default),
            None => (None, CursorIcon::Crosshair),
        }
    };
    t.hovered.set_if_changed(limb);
    cx.set_cursor(cursor);
}
/// Makes a limb of a stroke.
fn draw(
    (document, t): (Document, Tools),
    model: &Rc<Model>,
    line: &[Vec3],
    on: Option<Wood>,
    stays: bool,
) {
    let own = untrack(|| document.selected());
    let next = own.filter(|_| on.is_some() && !stays);
    let next = next.and_then(|id| bearer(model, id));
    // What the selected generator made is what the next one grows on.
    let on = on.map(|w| Wood {
        limb: w.limb.filter(|_| next.is_none()),
        ..w
    });
    let pad = Pad::kept(model, next.or(own));
    let Pad::Ready(board) = &*pad else { return };
    if line.len() < 3 {
        return;
    }
    let mut added = None;
    document.step(|m| {
        added = Some(board.add(m, line, on)?);
        Ok(())
    });
    let Some(limb) = added else { return };
    if own != Some(board.id) {
        document.select(board.id);
    }
    t.pick(document, whole(limb));
    if !has_leaves(model, board.id) {
        let text = "Nothing grows on this limb yet. Click Twigs in the library, and then Leaves";
        document.note.set(Some((false, text.into())));
    }
}
/// Adds a point to a limb where it was clicked.
fn split((document, t): (Document, Tools), board: &Board, limb: usize, place: Vec3) {
    let mut point = None;
    document.step(|m| {
        point = Some(board.split(m, limb, place)?);
        Ok(())
    });
    if let Some(point) = point {
        t.pick(document, single(limb, point));
    }
}

/// What the buttons do with all that is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Thinner,
    Thicker,
    Smooth,
    Duplicate,
    Delete,
}
/// Changes what is chosen, as one step to undo.
pub fn act(document: Document, t: Tools, act: Act) {
    let picks = untrack(|| t.picks(document));
    let model = document.model.get_untracked();
    let pad = Pad::kept(&model, untrack(|| document.selected()));
    let Pad::Ready(board) = &*pad else { return };
    if picks.is_empty() {
        return;
    }
    let reach = t.reach.get_untracked() as f32 / 100.;
    let mut next = Some(picks.clone());
    document.step(|m: &mut Model| -> Result<(), ModelError> {
        match act {
            Act::Thinner => board.transform(m, &picks, Change::Thick(1. / THICKER), reach),
            Act::Thicker => board.transform(m, &picks, Change::Thick(THICKER), reach),
            Act::Smooth => board.smooth(m, &picks),
            Act::Duplicate => {
                next = Some(board.duplicate(m, &picks)?);
                Ok(())
            }
            Act::Delete => {
                next = None;
                board.remove(m, &picks)
            }
        }
    });
    t.pick(document, next.unwrap_or_default());
}
/// What a key does for the tools. Whether it did something.
pub fn key(document: Document, t: Tools, k: &KeyEvent, held: Modifiers) -> bool {
    if !k.pressed {
        return false;
    }
    let on = untrack(|| t.on());
    let some = untrack(|| !t.picks(document).is_empty());
    let stamp = t.stamps.chosen.get_untracked();
    match &k.key {
        Key::Named(NamedKey::Escape) if stamp.is_some() => t.stamps.chosen.set(None),
        Key::Named(NamedKey::Delete | NamedKey::Backspace) if stamp.is_some() => {
            t.stamps.chosen.set(None);
            if let Some(stamp) = stamp {
                stamp::remove(document, stamp);
            }
        }
        Key::Named(NamedKey::Escape) if some => t.pick(document, Picks::new()),
        Key::Named(NamedKey::Escape) if on => t.take(Tool::View),
        Key::Named(NamedKey::Delete | NamedKey::Backspace) if some => {
            act(document, t, Act::Delete);
        }
        Key::Character(c) => {
            let c = c.to_lowercase();
            match (c.as_str(), held.command()) {
                ("a", true) if on => {
                    let model = document.model.get_untracked();
                    let pad = Pad::kept(&model, untrack(|| document.selected()));
                    let Pad::Ready(board) = &*pad else {
                        return false;
                    };
                    let all = (0..board.limbs.len()).flat_map(whole);
                    t.pick(document, all.collect());
                }
                ("d", true) if some => act(document, t, Act::Duplicate),
                ("[", false) if t.tool.get_untracked() == Tool::Stamp => {
                    t.stamps.resize(1. / 1.15);
                }
                ("]", false) if t.tool.get_untracked() == Tool::Stamp => t.stamps.resize(1.15),
                ("[", false) if t.tool.get_untracked() == Tool::Brush => t.brush.resize(1. / 1.15),
                ("]", false) if t.tool.get_untracked() == Tool::Brush => t.brush.resize(1.15),
                ("x", false) if t.tool.get_untracked() == Tool::Brush => {
                    t.brush.fewer.update(|f| *f = !*f);
                }
                ("+" | "=", false) if some => act(document, t, Act::Thicker),
                ("-", false) if some => act(document, t, Act::Thinner),
                (c, false) if !held.ctrl && !held.alt && !held.logo => {
                    let Some(tool) = Tool::ALL.into_iter().find(|t| t.key() == c) else {
                        return false;
                    };
                    t.take(tool);
                }
                _ => return false,
            }
        }
        _ => return false,
    }
    true
}

/// What to do next, for the line at the bottom.
pub fn hint(document: Document, t: Tools) -> String {
    if t.tool.get() == Tool::Stamp {
        return "Click the bark to put one there  ·  Drag one to move it  ·  Delete or Alt and click takes it away  ·  [ and ] change the size".into();
    }
    if t.tool.get() == Tool::Brush {
        let [first, second] = match t.brush.mode.get() {
            Mode::Density => ["more", "fewer"].map(|n| format!("for {n}")),
            Mode::Color => ["to colour", "to take the colour off"].map(String::from),
            Mode::Size => ["larger", "smaller"].map(|n| format!("for {n}")),
            Mode::Comb => ["to comb", "to let go of"].map(String::from),
        };
        let fewer = t.brush.fewer.get();
        let (now, other) = if fewer {
            (second, first)
        } else {
            (first, second)
        };
        let what = if t.brush.is_for_twigs() {
            "twigs"
        } else {
            "leaves"
        };
        return format!(
            "Paint {now} {what}  ·  Alt or X {other}  ·  [ and ] change the size  ·  Drag beside the plant to turn it"
        );
    }
    let text = match (&*t.pad(document), t.tool.get()) {
        (Pad::Other, _) => "Click a limb, or select a generator of branches in the hierarchy",
        (Pad::Crowded(n), _) => {
            return format!("{n} branches are too many to change by hand. Click a thicker limb");
        }
        (Pad::Ready(b), Tool::Draw) if b.limbs.is_empty() && b.ground => {
            "Drag upwards from the ground to draw a trunk"
        }
        (_, Tool::View | Tool::Brush | Tool::Stamp) => "",
        (_, Tool::Select) => {
            "Drag a point to bend, or a limb to move it  ·  Drag beside them to choose many  ·  Shift adds  ·  Right button turns the view"
        }
        (_, Tool::Lasso) => {
            "Draw a line around points to choose them  ·  Shift adds, Alt takes away  ·  Drag one of them to move all"
        }
        (_, Tool::Draw) => {
            "Drag from the wood to draw a limb  ·  Drag its points to bend it  ·  Drag beside the plant to turn it"
        }
        (_, Tool::Turn) => {
            "Drag to rotate what is chosen, or the limb beyond the point you drag  ·  Shift for steps of 15°"
        }
        (_, Tool::Twist) => {
            "Drag left or right to turn limbs around themselves, with all that is on them  ·  Shift for steps of 15°"
        }
        (_, Tool::Size) => {
            "Drag away from the ring to make limbs longer, towards it for shorter ones"
        }
        (_, Tool::Thick) => "Drag to the right for thicker wood, to the left for thinner",
        (_, Tool::Cut) => "Click a limb to cut it off there",
    };
    text.into()
}

fn circle(at: Point, radius: f32) -> Vec<Point> {
    let place = |i: i32| {
        let (sin, cos) = (i as f32 / 24. * PI).sin_cos();
        Point::new(at.x + cos * radius, at.y + sin * radius)
    };
    (0..=48).map(place).collect()
}
/// The limbs over the plant, with their points.
pub fn overlay(document: Document, options: Options) -> Element {
    Paint::with(move |pen| {
        let t = options.tools;
        if !t.on() {
            return;
        }
        let r: Rect = pen.rect();
        let lens = Lens::new(options.eye(document), r);
        let (calm, lit) = (pen.tones.accent_text, pen.tones.selection);
        let dark = Color::BLACK.with_alpha(0.65);
        if t.tool.get() == Tool::Stamp {
            let list = pen.cx.list();
            list.push_clip(r);
            let mut ring = |places: Vec<Vec3>, ink| {
                let line: Vec<Point> = places.into_iter().filter_map(|p| lens.see(p)).collect();
                list.polyline(&line, 4., dark);
                list.polyline(&line, 2., ink);
            };
            if let Some(places) =
                (t.stamps.chosen.get()).and_then(|of| stamp::ring_of(&document.model.get(), of))
            {
                ring(places, lit);
            }
            if let Some(spot) = t.stamps.at.get() {
                ring(spot.ring(t.stamps.width(&spot)), Color::WHITE);
            }
            list.pop_clip();
            return;
        }
        if t.tool.get() == Tool::Brush {
            pen.cx.list().push_clip(r);
            for mark in t.brush.marks.get().iter() {
                let [from, to] = [mark.from, mark.to].map(|p| lens.see(p));
                let Some((from, to)) = from.zip(to).filter(|p| r.contains(p.0)) else {
                    continue;
                };
                if apart(from, to) > 2. {
                    pen.cx.list().line(from, to, 1.5, mark.color);
                } else {
                    pen.dot(from.x, from.y, 3.25, dark);
                    pen.dot(from.x, from.y, 2.25, mark.color);
                }
            }
            if let Some(at) = t.brush.at.get() {
                let ring = circle(at, t.brush.size.get() as f32);
                let ink = match (t.brush.fewer.get(), t.brush.mode.get()) {
                    (true, _) => Color::from_hex(GOES),
                    (false, Mode::Color) => t.brush.color.get(),
                    _ => Color::from_hex(COMES),
                };
                let list = pen.cx.list();
                list.polyline(&ring, 3.5, dark);
                list.polyline(&ring, 1.5, ink);
            }
            pen.cx.list().pop_clip();
            return;
        }
        let (hovered, picks, tool) = (t.hovered.get(), t.picks(document), t.tool.get());
        let pad = t.pad(document);
        let list = pen.cx.list();
        list.push_clip(r);
        let path = |all: &mut dyn Iterator<Item = Vec3>| -> Vec<Point> {
            all.filter_map(|p| lens.see(p)).collect()
        };
        if let Pad::Ready(board) = &*pad {
            for (i, part) in board.skeleton.limbs().enumerate() {
                let spine = board.skeleton.plant.spine(part);
                let line = path(&mut spine.iter().map(|p| p.position));
                if picks.contains_key(&i) {
                    list.polyline(&line, 4.5, dark);
                    list.polyline(&line, 2.5, lit);
                } else if hovered == Some(i) {
                    list.polyline(&line, 2.5, calm);
                } else {
                    list.polyline(&line, 1.25, calm.with_alpha(0.6));
                }
            }
        }
        let line = t.line.get();
        if !line.is_empty() {
            let line = path(&mut line.iter().copied());
            list.polyline(&line, 5., dark);
            list.polyline(&line, 3., lit);
        }
        let mut region = (*t.region.get()).clone();
        if let Some(first) = region.first().copied() {
            region.push(first);
            list.polyline(&region, 3., dark);
            list.polyline(&region, 1.25, Color::WHITE);
        }
        let turns = matches!(tool, Tool::Turn | Tool::Twist | Tool::Size);
        if let (true, Pad::Ready(board)) = (turns, &*pad)
            && let Some(at) = pivot(board, &lens, &picks)
        {
            let ring = circle(at, 34.);
            list.polyline(&ring, 4., dark);
            list.polyline(&ring, 1.75, lit);
        }
        if let Pad::Ready(board) = &*pad {
            let shows = tool.shows(board);
            for (l, limb) in board.limbs.iter().enumerate() {
                let chosen = picks.get(&l);
                if chosen.is_none() && !shows {
                    continue;
                }
                for i in 0..limb.points.len() {
                    let at = lens.see(board.point(l, i)).filter(|p| r.contains(*p));
                    let Some(p) = at else { continue };
                    let (size, fill) = match chosen {
                        Some(points) if points.contains(&i) => (5.5, lit),
                        Some(_) => (4., Color::WHITE),
                        None => (2.25, Color::WHITE.with_alpha(0.85)),
                    };
                    pen.dot(p.x, p.y, size + 1.25, dark);
                    pen.dot(p.x, p.y, size, fill);
                }
            }
        }
        if let Some((at, text)) = t.gauge.get() {
            let wide = text.chars().count() as f32 * 7. + 16.;
            let b = Rect::from_xywh(at.x + 16., at.y - 30., wide, 22.);
            let (fill, edge, ink) = (pen.tones.overlay, pen.tones.edge, pen.bright());
            pen.frame(b, 4., fill, edge);
            pen.text(
                b.x() + 8.,
                b.center().y,
                &text,
                super::design::Face::Strong,
                ink,
            );
        }
        pen.cx.list().pop_clip();
    })
}

#[cfg(test)]
mod tests {
    use super::super::viewer::Eye;
    use super::*;
    use glam::Vec4;
    use std::collections::BTreeSet;
    use tree_model::{GeneratorId, Limb, examples::EXAMPLES};

    fn board(m: &Model, id: GeneratorId) -> Board {
        match Pad::of(m, Some(id)) {
            Pad::Ready(board) => board,
            _ => panic!("these can be drawn"),
        }
    }

    #[test]
    fn every_tool_has_a_key_of_its_own() {
        let keys: BTreeSet<_> = Tool::ALL.iter().map(|t| t.key()).collect();
        assert_eq!(keys.len(), Tool::ALL.len());
        for tool in Tool::ALL {
            let shown = format!("({})", tool.key().to_uppercase());
            assert!(tool.name().ends_with(&shown), "{}", tool.name());
        }
    }

    #[test]
    fn regions_add_and_take_away() {
        let picks = |all: &[(usize, &[usize])]| -> Picks {
            let one = |(l, p): &(usize, &[usize])| (*l, p.iter().copied().collect());
            all.iter().map(one).collect()
        };
        let old = picks(&[(0, &[1, 2]), (1, &[])]);
        let found = picks(&[(0, &[2, 3]), (1, &[0]), (2, &[4])]);
        let held = |shift, alt| Modifiers {
            shift,
            alt,
            ..Modifiers::default()
        };
        let with = |shift, alt| combined(old.clone(), found.clone(), held(shift, alt));
        assert_eq!(with(false, false), found);
        assert_eq!(
            with(true, false),
            picks(&[(0, &[1, 2, 3]), (1, &[]), (2, &[4])])
        );
        assert_eq!(with(false, true).get(&0), picks(&[(0, &[1])]).get(&0));
    }

    #[test]
    fn what_is_chosen_belongs_to_its_generator() {
        let m = (EXAMPLES[0].model)();
        let id = |name| m.generators().iter().find(|g| g.name == name).unwrap().id;
        let (trunk, boughs) = (id("Trunk"), id("Boughs"));
        let d = Document::new(m.clone());
        let t = Tools::new();
        t.take(Tool::Select);
        d.select(trunk);
        let count = |id| d.model.with(|m| m.generator(id).unwrap().drawn.len());
        t.pick(d, whole(0));
        act(d, t, Act::Thicker);
        assert_eq!((count(trunk), t.picks(d)), (1, whole(0)));
        d.select(boughs);
        assert!(t.picks(d).is_empty(), "it belongs to the trunk");
        let all = board(&d.model.get(), boughs).limbs.len();
        t.pick(d, single(1, 1));
        act(d, t, Act::Delete);
        assert_eq!((count(boughs), t.picks(d)), (all, Picks::new()));
        t.pick(d, whole(1));
        act(d, t, Act::Delete);
        assert_eq!(count(boughs), all - 1);
        for _ in 0..3 {
            d.apply(astra::nodegraph::Edit::Undo);
        }
        assert!(!d.can_undo() && count(trunk) == 0);
    }

    /// Choosing with a lasso, then moving all of it, without a window.
    #[test]
    fn a_lasso_chooses_and_a_drag_moves_all() {
        use astra::ui::{InputEvent, Ui};
        use astra::{Size, text::FontSystem};
        let m = (EXAMPLES.iter().find(|e| e.name == "Sakura").unwrap().model)();
        let id = |name| m.generators().iter().find(|g| g.name == name).unwrap().id;
        let (trunk, limbs) = (id("Trunk"), id("Limbs"));
        let d = Document::new(m);
        d.select(trunk);
        let options = Options::new();
        let eye = Eye::framing([[-6., 0., -6.], [6., 8., 6.]]);
        options.eye.set(Some(eye));
        let mut ui = Ui::new(FontSystem::new(), super::super::viewer::viewer(d, options));
        ui.set_size(Size::new(900., 600.));
        ui.frame(std::time::Duration::ZERO);
        let lens = Lens::new(eye, Rect::from_xywh(0., 0., 900., 600.));
        let mut stroke = |line: &[Point]| {
            let button = |pressed| InputEvent::PointerButton {
                button: PointerButton::Primary,
                pressed,
            };
            ui.handle_input(InputEvent::PointerMove(line[0]));
            ui.handle_input(button(true));
            for pair in line.windows(2) {
                for i in 1..=10 {
                    let p = pair[0] + (pair[1] - pair[0]) * (i as f32 / 10.);
                    ui.handle_input(InputEvent::PointerMove(p));
                }
            }
            ui.handle_input(button(false));
            ui.frame(std::time::Duration::ZERO);
        };
        let t = options.tools;
        // A click on a limb of another generator goes there.
        t.take(Tool::Select);
        let before = board(&d.model.get(), limbs);
        let seen = |l: usize, i: usize| lens.see(before.point(l, i)).unwrap();
        let far = (0..before.limbs.len()).max_by(|&a, &b| {
            let tip = |l: usize| seen(l, before.limbs[l].points.len() - 1).x;
            tip(a).total_cmp(&tip(b))
        });
        let far = far.unwrap();
        let last = before.limbs[far].points.len() - 1;
        stroke(&[(seen(far, last) + (seen(far, last - 1) - seen(far, last)) * 0.4)]);
        assert_eq!((d.selected(), t.picks(d)), (Some(limbs), whole(far)));
        // Around everything on the right.
        t.take(Tool::Lasso);
        let left = seen(far, last - 1).x.min(seen(far, last).x) - 3.;
        let corners = [(left, 5.), (895., 5.), (895., 595.), (left, 595.)];
        stroke(&corners.map(|(x, y)| Point::new(x, y)));
        let picks = t.picks(d);
        let ends = [last - 1, last];
        let places = ends.map(|i| seen(far, i));
        assert!(
            ends.iter().all(|i| picks[&far].contains(i)),
            "{places:?} right of {left}: {picks:?}"
        );
        // All go with the one that is dragged, as one step.
        let from = seen(far, last);
        t.reach.set(0.);
        stroke(&[from, from + (Point::new(0., -60.) - Point::new(0., 0.))]);
        let after = board(&d.model.get(), limbs);
        for (&l, points) in &picks {
            for &i in points.iter().filter(|&&i| i > 0) {
                let up = after.point(l, i) - before.point(l, i);
                let first = after.point(far, last) - before.point(far, last);
                assert!(up.y > 0.1 && up.distance(first) < 0.05, "{l}, {i}: {up}");
            }
        }
        assert_eq!(t.picks(d), picks);
        d.apply(astra::nodegraph::Edit::Undo);
        assert!(!d.can_undo());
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
        let s = options.tools;
        s.take(Tool::Draw);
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
        assert_eq!(s.picks(d), whole(1));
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
        assert_eq!((limbs().len(), s.picks(d)), (2, Picks::new()));
        // One step for each stroke.
        d.apply(astra::nodegraph::Edit::Undo);
        assert_eq!(limbs(), two);
        d.apply(astra::nodegraph::Edit::Undo);
        assert!(limbs().is_empty());
    }

    /// Painting over the crown, without a window.
    #[test]
    fn the_brush_thins_and_thickens() {
        use astra::ui::{InputEvent, Ui};
        use astra::{Size, text::FontSystem};
        let m = (EXAMPLES.iter().find(|e| e.name == "Sakura").unwrap().model)();
        let d = Document::new(m);
        let options = Options::new();
        let eye = Eye::framing([[-4., 0., -4.], [4., 7., 4.]]);
        options.eye.set(Some(eye));
        let mut ui = Ui::new(FontSystem::new(), super::super::viewer::viewer(d, options));
        ui.set_size(Size::new(900., 600.));
        ui.frame(std::time::Duration::ZERO);
        let mut paint = || {
            let button = |pressed| InputEvent::PointerButton {
                button: PointerButton::Primary,
                pressed,
            };
            ui.handle_input(InputEvent::PointerMove(Point::new(380., 220.)));
            ui.handle_input(button(true));
            for i in 1..=10 {
                let x = 380. + i as f32 * 14.;
                ui.handle_input(InputEvent::PointerMove(Point::new(x, 220.)));
            }
            ui.handle_input(button(false));
            ui.frame(std::time::Duration::ZERO);
        };
        let t = options.tools;
        t.take(Tool::Brush);
        let count = || {
            let plant = tree_grow::grow(&d.model.get(), tree_grow::Limits::default());
            let leaf = |p: &&tree_grow::Part| matches!(p.shape, tree_grow::Shape::Leaf(_));
            plant.parts.iter().filter(leaf).count()
        };
        let before = count();
        paint();
        let more = count();
        assert!(more > before + 50, "{before} {more}");
        assert!(t.brush.marks.get().is_empty() && t.draft.get().is_none());
        d.apply(astra::nodegraph::Edit::Undo);
        assert!(!d.can_undo() && count() == before, "one step");
        t.brush.fewer.set(true);
        paint();
        assert!(count() + 50 < before);
        // The same for twigs, with what is on them.
        d.apply(astra::nodegraph::Edit::Undo);
        t.brush.twigs.set(true);
        paint();
        assert!(count() + 50 < before);
        super::super::brush::reset(d, None);
        assert_eq!(count(), before);
        // Colours, sizes and ways change no numbers.
        t.brush.fewer.set(false);
        let grown = || tree_grow::grow(&d.model.get(), tree_grow::Limits::default());
        let plain = grown();
        for mode in [Mode::Color, Mode::Size, Mode::Comb] {
            t.brush.mode.set(mode);
            paint();
            let new = grown();
            assert_eq!(new.stains.is_empty(), mode != Mode::Color);
            assert_eq!(new.parts == plain.parts, mode == Mode::Color, "{mode:?}");
            assert_eq!(new.parts.len() == plain.parts.len(), mode != Mode::Size);
            super::super::brush::reset(d, None);
            assert!(grown() == plain);
        }
    }
}
