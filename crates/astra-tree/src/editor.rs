//! Astra Tree: an editor for trees and plants in Astra's editor look, built from its public
//! API. The window comes from Astra Terrain, so that both feel the same.
mod bars;
mod brush;
mod design;
mod details;
mod document;
pub mod files;
mod gallery;
mod grower;
mod hand;
mod hierarchy;
mod icons;
mod library;
mod life;
mod materials;
mod overlay;
mod parts;
mod pictures;
mod stamp;
mod strokes;
pub mod viewer;

use astra::layout::Axis;
use astra::reactive::{Signal, signal};
use astra::style::EditorTones;
use astra::ui::{ArrangeCx, Element, Event, EventCx, KeyEvent, PaintCx, Propagation, Widget};
use astra::widgets::{Dynamic, Icon};
use astra::{Key, Rect, Size};
use design::{COMPACT, GAP, ROOMY, STATUS, WIDE};
use document::Document;
pub use document::read;
use grower::{Grown, Job, Sketch, Sketches, Worker};
use parts::{Grip, Press};
use std::sync::Arc;
use tree_model::Model;
use viewer::{Eye, Options};

/// Panels, as the user sized and hid them.
#[derive(Clone, Copy)]
struct Panels {
    /// Widths of the library and of the details, and the viewport's height, once
    /// someone moved a handle. Until then they follow the window.
    library: Signal<f32>,
    details: Signal<f32>,
    viewport: Signal<f32>,
    library_open: Signal<bool>,
    details_open: Signal<bool>,
    viewport_open: Signal<bool>,
    graph_open: Signal<bool>,
    /// The window is too small for the wide sizes.
    compact: Signal<bool>,
}

impl Panels {
    /// All open, with the sizes of the design until the window says otherwise.
    fn new() -> Self {
        Self {
            library: signal(WIDE.library),
            details: signal(WIDE.details),
            viewport: signal(640.),
            library_open: signal(true),
            details_open: signal(true),
            viewport_open: signal(true),
            graph_open: signal(true),
            compact: signal(false),
        }
    }
}

/// The areas of the window.
struct Areas {
    title: Rect,
    toolbar: Rect,
    library: Rect,
    viewport: Rect,
    graph: Rect,
    details: Rect,
    status: Rect,
}
impl Areas {
    fn new(r: Rect, title: f32, p: Panels) -> Self {
        let sizes = sizes(r.size());
        let across = |y: f32, height: f32| Rect::from_xywh(r.x(), y, r.width(), height);
        let toolbar = across(r.y() + title, sizes.toolbar);
        let status = across(r.max.y - STATUS, STATUS);
        let (top, bottom) = (toolbar.max.y + GAP, status.y() - GAP);
        let side = |open: Signal<bool>, width: f32| if open.get() { width + GAP } else { 0. };
        let left = r.x() + side(p.library_open, p.library.get());
        let right = (r.max.x - side(p.details_open, p.details.get())).max(left + 160.);
        let split = match (p.viewport_open.get(), p.graph_open.get()) {
            (true, true) => {
                let room = (bottom - 120.).max(top + 60.);
                (top + p.viewport.get()).clamp(top + 60., room)
            }
            (true, false) => bottom,
            (false, _) => top - GAP,
        };
        Self {
            title: across(r.y(), title),
            toolbar,
            library: Rect::new(r.x(), top, left - GAP, bottom),
            viewport: Rect::new(left, top, right, split),
            graph: Rect::new(left, split + GAP, right, bottom.max(split + GAP)),
            details: Rect::new(right + GAP, top, r.max.x, bottom),
            status,
        }
    }
}

/// The sizes for a window of this size.
fn sizes(window: Size) -> design::Sizes {
    if window.width < ROOMY { COMPACT } else { WIDE }
}

/// The share of the height below the toolbar that the viewport has.
const VIEWPORT: f32 = 0.7;

/// The window: places the panels and keeps the plant up to date.
struct Window {
    document: Document,
    tools: hand::Tools,
    panels: Panels,
    grower: Worker<Job, Grown>,
    /// Paints what the nodes of the open material make.
    painter: Worker<Sketch, Sketches>,
    /// Wait for the plant instead of showing the window without it, for screenshots.
    patient: bool,
    /// The size the panels were last fitted to.
    fitted: Size,
    /// Height of the title bar, which the system decides on some platforms.
    height: f32,
}
impl Window {
    /// Sizes for a window of this size, unless someone chose their own.
    fn fit(&mut self, size: Size) {
        if self.fitted == size {
            return;
        }
        let before = std::mem::replace(&mut self.fitted, size);
        let share = |s: Size| {
            let bars = 30. + sizes(s).toolbar + STATUS + 2. * GAP;
            ((s.height - bars) * VIEWPORT).round()
        };
        let p = self.panels;
        let first = before == Size::ZERO;
        for (signal, now, then) in [
            (p.library, sizes(size).library, sizes(before).library),
            (p.details, sizes(size).details, sizes(before).details),
        ] {
            if first || signal.get_untracked() == then {
                signal.set_if_changed(now);
            }
        }
        if first || p.viewport.get_untracked() == share(before) {
            p.viewport.set_if_changed(share(size));
        }
        p.compact.set_if_changed(sizes(size).compact);
    }
}
impl Widget for Window {
    fn arrange(&mut self, cx: &mut ArrangeCx<'_>) {
        let r = cx.rect();
        self.fit(r.size());
        let p = self.panels;
        self.height = cx.child_hints()[0].height.preferred;
        let a = Areas::new(r, self.height, p);
        let hidden = Rect::from_xywh(r.max.x, r.max.y, 0., 0.);
        let when = |on: bool, r| if on { r } else { hidden };
        let both = p.viewport_open.get() && p.graph_open.get();
        let upright = |x: f32| Rect::new(x - 3., a.library.y(), x + 3., a.library.max.y);
        let spots = [
            a.title,
            a.title,
            a.toolbar,
            when(p.library_open.get(), a.library),
            when(p.viewport_open.get(), a.viewport),
            when(p.graph_open.get(), a.graph),
            when(p.details_open.get(), a.details),
            a.status,
            when(p.library_open.get(), upright(a.library.max.x + GAP / 2.)),
            when(p.details_open.get(), upright(a.details.x() - GAP / 2.)),
            when(
                both,
                Rect::new(
                    a.graph.x(),
                    a.graph.y() - GAP / 2. - 3.,
                    a.graph.max.x,
                    a.graph.y() - GAP / 2. + 3.,
                ),
            ),
        ];
        for (i, spot) in spots.into_iter().enumerate() {
            cx.place_child(i, spot);
        }
    }
    fn paint(&mut self, cx: &mut PaintCx<'_>) {
        let mut job = self.document.job();
        if self.tools.on() {
            // Hands work on the plant as it was made, not on how it is at another time.
            job.model.life = tree_model::Life::default();
        }
        self.grower.send(job);
        if let Some(sketch) = self.document.sketch() {
            self.painter.send(sketch);
        }
        if self.grower.is_busy() || self.painter.is_busy() {
            cx.request_animation();
        }
        let window = cx.rect();
        let tones = EditorTones::resolve(&cx.styles());
        let list = cx.list();
        list.fill_rect(window, tones.split);
        // The bars, with the darker one behind the title. They end where the panels start.
        let a = Areas::new(window, self.height, self.panels);
        list.fill_rect(a.title, tones.recess);
        list.fill_rect(a.toolbar, tones.toolbar);
        let line = Rect::from_xywh(window.x(), a.toolbar.y(), window.width(), 1.);
        list.fill_rect(line, tones.split);
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: &Event) -> Propagation {
        if let Event::Key(k) = event {
            return self.shortcut(cx, k);
        }
        let Event::AnimationFrame { .. } = event else {
            return Propagation::Continue;
        };
        let document = self.document;
        while let Some(grown) = self.grower.next(self.patient) {
            document.grown.set(Some(Arc::new(grown)));
        }
        while let Some(sketches) = self.painter.next(self.patient) {
            document.hang(sketches);
        }
        document.busy.set_if_changed(self.grower.is_busy());
        if self.grower.is_busy() || self.painter.is_busy() {
            cx.request_animation();
        }
        Propagation::Continue
    }
}

impl Window {
    fn shortcut(&self, cx: &mut EventCx<'_>, k: &KeyEvent) -> Propagation {
        let held = cx.modifiers();
        if hand::key(self.document, self.tools, k, held) {
            return Propagation::Stop;
        }
        let Key::Character(key) = &k.key else {
            return Propagation::Continue;
        };
        if !k.pressed || !held.command() {
            return Propagation::Continue;
        }
        let document = self.document;
        match (key.to_lowercase().as_str(), held.shift) {
            ("n", false) => document.clear(),
            ("o", false) => files::open(cx, document),
            ("s", false) => files::save(cx, document),
            ("s", true) => files::save_as(cx, document),
            ("z", false) => document.apply(astra::nodegraph::Edit::Undo),
            ("z", true) => document.apply(astra::nodegraph::Edit::Redo),
            _ => return Propagation::Continue,
        }
        Propagation::Stop
    }
}

/// The window with a model. `patient` waits for the plant before the second frame, for
/// screenshots and tests. Without an `eye`, the whole plant is seen.
pub fn root(
    model: Model,
    file: Option<std::path::PathBuf>,
    (quality, eye): (usize, Option<Eye>),
    patient: bool,
) -> Element {
    let document = Document::with_file(model, file);
    document.quality.set(quality);
    let options = Options::new();
    options.eye.set(eye);
    let panels = Panels::new();
    let window = Window {
        document,
        tools: options.tools,
        panels,
        grower: Worker::start(grower::once),
        painter: Worker::start(grower::sketch),
        patient,
        fitted: Size::ZERO,
        height: 0.,
    };
    let sized = move |build: fn(Document, Panels, design::Sizes) -> Element| {
        Dynamic::new(
            move || panels.compact.get(),
            move |&small| build(document, panels, if small { COMPACT } else { WIDE }),
        )
    };
    Element::new(window).children([
        bars::title_bar(document, panels),
        bars::model_name(document),
        bars::toolbar(document),
        Element::from(sized(library::panel)).clip(true),
        overlay::viewport(document, options, panels).clip(true),
        hierarchy::panel(document, panels).clip(true),
        Element::from(sized(details::panel)).clip(true),
        bars::status_bar(document),
        Grip::new(Axis::Horizontal, panels.library, true, (180., 480.)).into(),
        Grip::new(Axis::Horizontal, panels.details, false, (300., 640.)).into(),
        Grip::new(Axis::Vertical, panels.viewport, true, (60., 4000.)).into(),
    ])
}

/// Nothing but a plant, for the pictures of the library. `aspect` is width by height.
pub fn portrait(model: Model, quality: usize, aspect: f32) -> Element {
    let document = Document::with_file(model, None);
    document.quality.set(quality);
    let grown = grower::once(&document.job());
    let options = Options::new();
    options.portrait.set(true);
    options.sun.set(60.);
    (options.eye).set(Some(Eye::portrait(grown.mesh.bounds, aspect)));
    document.grown.set(Some(Arc::new(grown)));
    viewer::viewer(document, options)
}

/// A small icon on the strip of a dock.
fn strip_button(
    name: impl Into<String>,
    icon: Icon,
    action: impl FnMut(&mut EventCx<'_>) + 'static,
) -> Element {
    let small = icon == icons::CLOSE;
    Press::new(
        name,
        Size::new(22., 22.),
        move |pen, state| {
            let r = pen.rect();
            if state.hovered {
                let hover = pen.tones.hover;
                pen.fill(r, 3., hover);
            }
            let ink = if state.hovered {
                pen.bright()
            } else {
                pen.dim()
            };
            let size = if small { 12. } else { 16. };
            pen.icon(icon, r.center().x, r.center().y, size, ink);
        },
        action,
    )
    .tip()
}
fn close_button(name: &str, open: Signal<bool>) -> Element {
    strip_button(name, icons::CLOSE, move |_| open.set(false))
}
