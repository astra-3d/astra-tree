//! The viewport and the controls that lie on top of it.
use super::brush::{self, COLORS, Mode, SIZES};
use super::design::{At, DOCK, Face, Pen};
use super::document::Document;
use super::hand::{self, Act, Tool, Tools};
use super::parts::{Look, Paint, Pins, Press, button};
use super::stamp::{self, Thing};
use super::viewer::{self, Options};
use super::{Panels, close_button, icons, life, strip_button};
use astra::reactive::Signal;
use astra::ui::{Element, EventCx};
use astra::widgets::{ColorPicker, Icon, Slider};
use astra::{Color, Point, Rect, Size};

const HEIGHT: f32 = 28.;
const INSET: f32 = 12.;
/// The blocks from left to right: what is shown, the wind, the sun, and the camera.
const WIDTHS: [f32; 4] = [348., 214., 154., 108.];
const NARROW: [f32; 4] = [124., 120., 0., 32.];
/// What can be done with all that is chosen.
const ACTS: [(Act, &str, Icon, f32); 5] = [
    (Act::Thinner, "Thinner", icons::THIN, 74.),
    (Act::Thicker, "Thicker", icons::THICK, 76.),
    (Act::Smooth, "Smooth", icons::WAVES, 74.),
    (Act::Duplicate, "Duplicate", icons::COPY, 86.),
    (Act::Delete, "Delete", icons::TRASH, 70.),
];
/// The name and the slider for how far a limb bends.
const SOFT: f32 = 148.;
/// A button of the tools.
const TOOL: f32 = 28.;

/// Whether there is no room for the full texts.
fn narrow(r: Rect) -> bool {
    r.width() < WIDTHS.iter().sum::<f32>() + 3. * 8. + 2. * INSET
}
/// The place of a block over the viewport `r`.
fn block(r: Rect, i: usize) -> Rect {
    let widths = if narrow(r) { NARROW } else { WIDTHS };
    let before = widths[..i].iter().filter(|w| **w > 0.);
    let x: f32 = before.map(|w| w + 8.).sum();
    Rect::from_xywh(r.x() + INSET + x, r.y() + DOCK + INSET, widths[i], HEIGHT)
}
/// The panel with the tools, and how many of them are below each other.
fn palette(r: Rect) -> (Rect, usize) {
    let y = block(r, 0).max.y + 8.;
    let count = Tool::ALL.len();
    // Two beside each other where there is no room for one column above the axes.
    let one = r.max.y - 90. - y >= count as f32 * (TOOL + 2.) + 4.;
    let rows = if one { count } else { count.div_ceil(2) };
    let columns = count.div_ceil(rows) as f32;
    let (w, h) = (columns, rows as f32);
    let size = |n: f32| n * (TOOL + 2.) + 4.;
    let place = Rect::from_xywh(r.x() + INSET, y, size(w), size(h));
    (place, rows)
}
/// How wide a button for what is chosen is.
fn act_width(r: Rect, i: usize) -> f32 {
    if r.width() < 680. { 28. } else { ACTS[i].3 }
}
/// The row for what is chosen, beside the tools.
fn row(r: Rect) -> Rect {
    let first = palette(r).0;
    let acts: f32 = (0..ACTS.len()).map(|i| act_width(r, i) + 2.).sum();
    Rect::from_xywh(first.max.x + 8., first.y(), acts + SOFT + 6., HEIGHT)
}
/// How wide a button for a stamp is, and the slider for their size after them.
fn stamp_width(r: Rect, i: usize) -> f32 {
    const WIDE: [f32; 6] = [62., 64., 78., 104., 62., 140.];
    match (tight(r), i) {
        (true, 5) => 74.,
        (true, _) => 28.,
        _ => WIDE[i],
    }
}
/// The place of one of them, or of all.
fn stamp_at(r: Rect, i: Option<usize>) -> Rect {
    let first = palette(r).0;
    let x = |i: usize| (0..i).map(|i| stamp_width(r, i) + 2.).sum::<f32>();
    let (left, y) = (first.max.x + 8., first.y());
    match i {
        // With a gap before the slider, and its name if there is room.
        Some(5) => {
            let name = if tight(r) { 0. } else { 34. };
            let wide = stamp_width(r, 5) - name;
            Rect::from_xywh(left + 9. + x(5) + name, y + 3., wide, HEIGHT - 6.)
        }
        Some(i) => Rect::from_xywh(left + 3. + x(i), y + 3., stamp_width(r, i), HEIGHT - 6.),
        None => Rect::from_xywh(left, y, x(6) + 10., HEIGHT),
    }
}
/// The settings of the brush.
#[derive(Clone, Copy, PartialEq)]
enum Setting {
    Mode(Mode),
    Twigs(bool),
    /// The first or the second way to use a mode.
    Way(Mode, bool),
    /// One of the colours, and the one of someone's own.
    Color(usize),
    Own,
    Size,
    Strength,
    Reset,
}
impl Setting {
    fn all() -> Vec<Self> {
        let mut all: Vec<_> = Mode::ALL.map(Self::Mode).into();
        all.extend([false, true].map(Self::Twigs));
        for mode in Mode::ALL {
            all.extend([false, true].map(|second| Self::Way(mode, second)));
        }
        all.extend((0..COLORS.len()).map(Self::Color));
        all.extend([Self::Own, Self::Size, Self::Strength, Self::Reset]);
        all
    }
    /// The row it is in, for a mode in which it is shown.
    fn row(self, mode: Mode) -> Option<usize> {
        match self {
            Self::Mode(_) => Some(0),
            // Only leaves are coloured.
            Self::Twigs(_) => (mode != Mode::Color).then_some(0),
            Self::Way(of, _) => (of == mode).then_some(1),
            Self::Color(_) | Self::Own => (mode == Mode::Color).then_some(1),
            _ => Some(1),
        }
    }
    /// How wide it is, and the gap after it.
    fn width(self, small: bool) -> (f32, f32) {
        match self {
            Self::Color(_) => (18., 2.),
            Self::Own => (28., 8.),
            Self::Size | Self::Strength if small => (74., 8.),
            Self::Size => (132., 8.),
            Self::Strength => (160., 8.),
            Self::Mode(Mode::Comb) => (if small { 28. } else { 74. }, 8.),
            Self::Twigs(true) | Self::Way(_, true) => (if small { 28. } else { 80. }, 8.),
            _ => (if small { 28. } else { 80. }, 2.),
        }
    }
}
/// The place of one of the rows of the brush.
fn brush_row(r: Rect, row: usize, mode: Mode) -> Rect {
    let first = palette(r).0;
    let shown = Setting::all()
        .into_iter()
        .filter(|s| s.row(mode) == Some(row));
    let wide: f32 = shown
        .map(|s| s.width(tight(r)).0 + s.width(tight(r)).1)
        .sum();
    let y = first.y() + row as f32 * (HEIGHT + 6.);
    Rect::from_xywh(first.max.x + 8., y, wide, HEIGHT)
}
fn tight(r: Rect) -> bool {
    r.width() < 760.
}
/// The place of a setting of the brush, if it is shown.
fn setting_at(r: Rect, of: Setting, mode: Mode) -> Option<Rect> {
    let row = brush_row(r, of.row(mode)?, mode);
    let before = Setting::all().into_iter().take_while(|s| *s != of);
    let before = before.filter(|s| s.row(mode) == of.row(mode));
    let x: f32 = before
        .map(|s| s.width(tight(r)).0 + s.width(tight(r)).1)
        .sum();
    let wide = of.width(tight(r)).0;
    Some(Rect::from_xywh(
        row.x() + 3. + x,
        row.y() + 3.,
        wide,
        HEIGHT - 6.,
    ))
}
/// The part of it that is a slider, beside its name.
fn slider_at(b: Rect, of: Setting) -> Rect {
    let name = match of {
        _ if b.width() < 80. => 0.,
        Setting::Size => 30.,
        Setting::Strength => 56.,
        _ => 0.,
    };
    Rect::from_xywh(b.x() + name, b.y(), b.width() - name, b.height())
}
/// The place of the editor for colours.
fn picker_at(r: Rect) -> Rect {
    let row = brush_row(r, 1, Mode::Color);
    Rect::from_xywh(row.x(), row.max.y + 6., 236., 196.)
}
/// A button that sets something of the brush, and is lit while it is so.
fn sets<T: PartialEq + Copy + 'static>(
    (name, about, icon): (&'static str, &'static str, Icon),
    of: Signal<T>,
    is: T,
) -> Element {
    let size = Size::new(60., HEIGHT - 6.);
    let set = move |_: &mut EventCx<'_>| of.set_if_changed(is);
    button(about, icon, name, false, Look::Bare, size, set)
        .on(astra::reactive::memo(move || of.get() == is))
        .tip()
}
/// A square in a colour.
fn swatch(t: Tools, hex: u32) -> Element {
    let (color, of) = (Color::from_hex(hex), t.brush);
    let lit = astra::reactive::memo(move || of.color.get() == color);
    Press::new(
        format!("Paint with #{hex:06x}"),
        Size::new(18., HEIGHT - 6.),
        move |pen, state| {
            let r = pen.rect();
            let edge = if state.on || state.hovered {
                pen.bright()
            } else {
                pen.tones.edge
            };
            pen.frame(r.inflate(0., -2.), 3., color, edge);
        },
        move |_| {
            of.color.set_if_changed(color);
            of.fewer.set_if_changed(false);
        },
    )
    .on(lit)
    .into()
}
/// The control for a setting of the brush.
fn setting(document: Document, t: Tools, of: Setting) -> Element {
    let b = t.brush;
    match of {
        Setting::Mode(mode) => {
            let texts = match mode {
                Mode::Density => ("Density", "How many there are", icons::DENSITY),
                Mode::Color => (
                    "Colour",
                    "The colour of leaves and blossoms",
                    icons::PALETTE,
                ),
                Mode::Size => ("Size", "How large they are", icons::STRETCH),
                Mode::Comb => ("Comb", "The way they grow, as with hair", icons::COMB),
            };
            sets(texts, b.mode, mode)
        }
        Setting::Twigs(false) => {
            let texts = ("Leaves", "Brush leaves and blossoms", icons::LEAF);
            sets(texts, b.twigs, false)
        }
        Setting::Twigs(true) => {
            let texts = ("Twigs", "Brush twigs with all on them", icons::BRANCH);
            sets(texts, b.twigs, true)
        }
        Setting::Way(mode, second) => {
            let name = mode.ways()[usize::from(second)];
            let (about, icon) = match (mode, second) {
                (Mode::Comb, false) => ("Lay them the way you paint (X)", icons::COMB),
                (Mode::Color, false) => ("Colour them (X)", icons::BRUSH),
                (_, false) => ("Let them become more (X)", icons::THICK),
                (Mode::Color | Mode::Comb, true) => {
                    ("Bring back what was there (X, or hold Alt)", icons::RESET)
                }
                (_, true) => ("Let them become less (X, or hold Alt)", icons::THIN),
            };
            sets((name, about, icon), b.fewer, second)
        }
        Setting::Color(i) => swatch(t, COLORS[i]),
        Setting::Own => Press::new(
            "Another colour",
            Size::new(28., HEIGHT - 6.),
            move |pen, state| {
                let r = pen.rect();
                let edge = if state.on || state.hovered {
                    pen.bright()
                } else {
                    pen.tones.edge
                };
                let color = b.color.get();
                pen.frame(r.inflate(0., -2.), 3., color, edge);
                let dark = Color::BLACK.with_alpha(0.75);
                pen.icon(icons::DOWN, r.center().x, r.center().y, 12., dark);
            },
            move |_| b.picking.update(|p| *p = !*p),
        )
        .on(b.picking)
        .tip(),
        Setting::Size => Slider::new("Size of the brush ([ and ])", b.size, SIZES.0..=SIZES.1)
            .precision(0)
            .step(1.)
            .unlabelled()
            .into(),
        Setting::Strength => Slider::new("How much one stroke does", b.strength, 5.0..=100.)
            .precision(0)
            .step(1.)
            .unit("%")
            .unlabelled()
            .into(),
        Setting::Reset => button(
            "Take back all that was brushed",
            icons::RESET,
            "Reset",
            false,
            Look::Bare,
            Size::new(60., HEIGHT - 6.),
            move |_| brush::reset(document, None),
        )
        .disabled(astra::reactive::memo(move || !brush::is_used(document)))
        .tip(),
    }
}
fn frame(pen: &mut Pen<'_, '_>, r: Rect) {
    let t = pen.tones;
    pen.frame(r, 4., t.overlay, t.edge);
}

fn switch(name: &'static str, icon: Icon, on: Signal<bool>) -> Element {
    Press::new(
        name,
        Size::new(24., 22.),
        move |pen, state| {
            let r = pen.rect();
            let y = r.center().y;
            let t = pen.tones;
            if state.on {
                pen.fill(r, 2., t.toggled);
            } else if state.hovered {
                pen.fill(r, 2., t.hover);
            }
            let ink = if state.on { t.accent_text } else { pen.ink() };
            if r.width() < 40. {
                pen.icon(icon, r.center().x, y, 16., ink);
                return;
            }
            pen.icon(icon, r.x() + 14., y, 16., ink);
            let text = if state.on { pen.bright() } else { pen.ink() };
            pen.text(r.x() + 27., y, name, Face::Small, text);
        },
        move |_| on.update(|v| *v = !*v),
    )
    .on(on)
    .tip()
}

/// A line at the bottom that says what to do.
fn say(pen: &mut Pen<'_, '_>, r: Rect, text: &str) {
    // As wide as there is room beside the axes.
    let wide = (text.chars().count() as f32 * 5.4 + 28.).min(r.width() - 220.);
    if wide < 120. {
        return;
    }
    let b = Rect::from_xywh(
        (r.center().x - wide / 2.).round(),
        r.max.y - INSET - HEIGHT,
        wide,
        HEIGHT,
    );
    frame(pen, b);
    let ink = pen.ink();
    pen.fit(
        b.x() + 14.,
        b.center().y,
        wide - 28.,
        text,
        Face::Small,
        ink,
    );
}
/// A button for what is chosen.
fn act(i: usize, document: Document, t: Tools) -> Element {
    let (act, name, icon, wide) = ACTS[i];
    let size = Size::new(wide, HEIGHT - 6.);
    let run = move |_: &mut EventCx<'_>| hand::act(document, t, act);
    button(name, icon, name, false, Look::Bare, size, run).into()
}
/// A button of the tools.
fn tool(tool: Tool, t: Tools) -> Element {
    let press = Press::new(
        tool.name(),
        Size::new(TOOL, TOOL),
        move |pen, state| {
            let r = pen.rect();
            let tones = pen.tones;
            if state.on {
                pen.fill(r, 3., tones.primary);
            } else if state.hovered {
                pen.fill(r, 3., tones.hover);
            }
            let ink = if state.on { pen.bright() } else { pen.ink() };
            pen.icon(tool.icon(), r.center().x, r.center().y, 17., ink);
        },
        move |_| t.take(tool),
    );
    press
        .on(astra::reactive::memo(move || t.tool.get() == tool))
        .tip()
}

pub fn viewport(document: Document, options: Options, panels: Panels) -> Element {
    let t = options.tools;
    let camera = Press::new(
        "Show the whole plant",
        Size::new(108., HEIGHT),
        |pen, state| {
            let r = pen.rect();
            frame(pen, r);
            if state.hovered {
                let hover = pen.tones.hover;
                pen.fill(r.inflate(-1., -1.), 3., hover);
            }
            let ink = pen.ink();
            pen.icon(icons::HOME, r.x() + 16., r.center().y, 16., ink);
            if r.width() > 40. {
                pen.text(r.x() + 30., r.center().y, "Whole plant", Face::Small, ink);
            }
        },
        move |_| options.eye.set(None),
    );
    let mut layout = Pins::layout()
        .at(
            |r| Rect::new(r.x(), r.y() + DOCK, r.max.x, r.max.y),
            viewer::viewer(document, options),
        )
        .at(
            |r| Rect::new(r.x(), r.y() + DOCK, r.max.x, r.max.y),
            hand::overlay(document, options),
        )
        .at(
            |r| Rect::from_xywh(r.x(), r.y(), r.width(), DOCK),
            Paint::with(|pen| {
                let r = pen.rect();
                pen.dock(r, "Viewport", icons::CUBE, 134.);
            }),
        )
        .at(
            |r| Rect::from_xywh(r.x() + 110., r.y() + 4., 20., 20.),
            close_button("Close the viewport", panels.viewport_open),
        )
        .at(
            |r| Rect::from_xywh(r.max.x - 27., r.y() + 3., 22., 22.),
            strip_button("Only the viewport", icons::FIT, move |_| {
                panels.graph_open.update(|v| *v = !*v);
            }),
        )
        .at(
            |r| Rect::from_xywh(r.x(), r.max.y - 90., 100., 90.),
            axes(document, options),
        )
        .at(
            |r| r,
            Paint::with(move |pen| {
                let r = pen.rect();
                for i in 0..WIDTHS.len() - 1 {
                    let b = block(r, i);
                    if i == 2 && narrow(r) {
                        continue;
                    }
                    frame(pen, b);
                }
                frame(pen, palette(r).0);
                if t.on() {
                    say(pen, r, &hand::hint(document, t));
                    if t.tool.get() == Tool::Stamp {
                        frame(pen, stamp_at(r, None));
                        if !tight(r) {
                            let (b, ink) = (stamp_at(r, Some(5)), pen.ink());
                            pen.text(b.x() - 30., b.center().y, "Size", Face::Small, ink);
                        }
                    }
                    if t.tool.get() == Tool::Brush {
                        let mode = t.brush.mode.get();
                        frame(pen, brush_row(r, 0, mode));
                        frame(pen, brush_row(r, 1, mode));
                        if mode == Mode::Color && t.brush.picking.get() {
                            frame(pen, picker_at(r));
                        }
                        let ink = pen.ink();
                        for (of, name) in [(Setting::Size, "Size"), (Setting::Strength, "Strength")]
                        {
                            if let Some(b) = setting_at(r, of, mode).filter(|b| b.width() >= 80.) {
                                pen.text(b.x(), b.center().y, name, Face::Small, ink);
                            }
                        }
                    }
                    if !t.picks(document).is_empty() {
                        let row = row(r);
                        frame(pen, row);
                        let ink = pen.ink();
                        let x = row.max.x - SOFT + 4.;
                        pen.text(x, row.center().y, "Soft", Face::Small, ink);
                    }
                }
                if !narrow(r) {
                    let (sun, b) = (pen.tones.warning, block(r, 2));
                    pen.icon(icons::SUN, b.x() + 15., b.center().y, 16., sun);
                }
            }),
        );
    let shown = [
        ("Leaves", icons::LEAF, options.leaves),
        ("Shadows", icons::SHADOW, options.shadows),
        ("Ground", icons::GROUND, options.ground),
        ("Mark selected", icons::SELECT, options.marks),
    ];
    for (i, (name, icon, on)) in shown.into_iter().enumerate() {
        layout = layout.at(
            move |r| {
                let b = block(r, 0);
                let (x, w) = if narrow(r) {
                    (3. + i as f32 * 30., 28.)
                } else {
                    [(3., 72.), (77., 82.), (161., 76.), (239., 106.)][i]
                };
                Rect::from_xywh(b.x() + x, b.y() + 3., w, HEIGHT - 6.)
            },
            switch(name, icon, on),
        );
    }
    layout = layout
        .at(
            |r| {
                let b = block(r, 1);
                let w = if narrow(r) { 28. } else { 66. };
                Rect::from_xywh(b.x() + 3., b.y() + 3., w, HEIGHT - 6.)
            },
            switch("Wind", icons::WAVES, options.wind),
        )
        .at(
            |r| {
                let b = block(r, 1);
                let x = if narrow(r) { 34. } else { 74. };
                Rect::from_xywh(b.x() + x, b.y() + 3., b.width() - x - 4., HEIGHT - 6.)
            },
            Slider::new("Strength of the wind", options.strength, 0.0..=1.)
                .precision(2)
                .step(0.01)
                .unlabelled(),
        )
        .at(
            |r| {
                let b = block(r, 2);
                if narrow(r) {
                    return Rect::from_xywh(r.x(), r.max.y, 0., 0.);
                }
                Rect::from_xywh(b.x() + 29., b.y() + 3., b.width() - 33., HEIGHT - 6.)
            },
            Slider::new("Direction of the sun", options.sun, 0.0..=360.)
                .precision(0)
                .step(1.)
                .unit("°")
                .unlabelled(),
        )
        .at(|r| block(r, 3), camera.tip());
    let shown = move |r: Rect, at: &dyn Fn(Rect) -> Rect| {
        if t.picks(document).is_empty() {
            Rect::from_xywh(r.x(), r.max.y, 0., 0.)
        } else {
            at(row(r))
        }
    };
    for i in 0..ACTS.len() {
        layout = layout.at(
            move |r| {
                shown(r, &|row| {
                    let x: f32 = (0..i).map(|i| act_width(r, i) + 2.).sum();
                    let wide = act_width(r, i);
                    Rect::from_xywh(row.x() + 3. + x, row.y() + 3., wide, HEIGHT - 6.)
                })
            },
            act(i, document, t),
        );
    }
    layout = layout.at(
        move |r| {
            shown(r, &|row| {
                let wide = SOFT - 34.;
                Rect::from_xywh(row.max.x - wide - 4., row.y() + 3., wide, HEIGHT - 6.)
            })
        },
        Slider::new("How far a limb bends with a point", t.reach, 0.0..=100.)
            .precision(0)
            .step(1.)
            .unit("%")
            .unlabelled(),
    );
    let nowhere = |r: Rect| Rect::from_xywh(r.x(), r.max.y, 0., 0.);
    // The tools explain themselves in the same place, and show the plant as it was made.
    layout = layout.at(
        move |r| if t.on() { nowhere(r) } else { life::place(r) },
        life::panel(document),
    );
    for (i, thing) in Thing::ALL.into_iter().enumerate() {
        let texts = (thing.name(), thing.about(), thing.icon());
        layout = layout.at(
            move |r| {
                if t.tool.get() == Tool::Stamp {
                    stamp_at(r, Some(i))
                } else {
                    nowhere(r)
                }
            },
            sets(texts, t.stamps.thing, thing),
        );
    }
    let sizes = stamp::SIZES.0..=stamp::SIZES.1;
    layout = layout.at(
        move |r| {
            if t.tool.get() == Tool::Stamp {
                stamp_at(r, Some(5))
            } else {
                nowhere(r)
            }
        },
        Slider::new(
            "Size compared to the branch ([ and ])",
            t.stamps.size,
            sizes,
        )
        .precision(0)
        .step(1.)
        .unit("%")
        .unlabelled(),
    );
    for of in Setting::all() {
        layout = layout.at(
            move |r| {
                let place = setting_at(r, of, t.brush.mode.get());
                let place = place.filter(|_| t.tool.get() == Tool::Brush);
                place.map_or_else(|| nowhere(r), |b| slider_at(b, of))
            },
            setting(document, t, of),
        );
    }
    layout = layout.at(
        move |r| {
            let b = t.brush;
            let open = t.tool.get() == Tool::Brush && b.mode.get() == Mode::Color;
            if open && b.picking.get() {
                picker_at(r).inflate(-10., -8.)
            } else {
                nowhere(r)
            }
        },
        ColorPicker::new("Colour", t.brush.color),
    );
    for (i, one) in Tool::ALL.into_iter().enumerate() {
        layout = layout.at(
            move |r| {
                let (panel, rows) = palette(r);
                let step = |n: usize| 3. + n as f32 * (TOOL + 2.);
                let (x, y) = (panel.x() + step(i / rows), panel.y() + step(i % rows));
                Rect::from_xywh(x, y, TOOL, TOOL)
            },
            tool(one, t),
        );
    }
    layout.build()
}

/// Which way the axes point. Up is Y, as in glTF.
fn axes(document: Document, options: Options) -> Element {
    Paint::with(move |pen| {
        let r = pen.rect();
        let origin = Point::new(r.x() + 48., r.max.y - 42.);
        let [right, up, forward] = options.eye(document).axes().map(|v| v.to_array());
        let mut ends = [
            (0, "X", 0xFFAAAA_u32),
            (1, "Y", 0xA6E7A1),
            (2, "Z", 0xA6DBFF),
        ]
        .map(|(i, name, color)| (forward[i], right[i], -up[i], name, color));
        // The far ones first.
        ends.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, x, y, name, color) in ends {
            let color = Color::from_hex(color);
            let end = |length: f32| Point::new(origin.x + x * length, origin.y + y * length);
            pen.cx.list().line(origin, end(28.), 2., color);
            let at = end(39.);
            pen.text_at(At::Middle, at.x, at.y, name, Face::Caption, color);
        }
        let (dark, white) = (pen.styles.palette.anchors.background, pen.bright());
        pen.dot(origin.x, origin.y, 5., dark);
        pen.dot(origin.x, origin.y, 3.5, white);
    })
}
