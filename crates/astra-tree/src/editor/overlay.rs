//! The viewport and the controls that lie on top of it.
use super::brush::{self, SIZES};
use super::design::{At, DOCK, Face, Pen};
use super::document::Document;
use super::hand::{self, Act, Tool, Tools};
use super::parts::{Look, Paint, Pins, Press, button};
use super::viewer::{self, Options};
use super::{Panels, close_button, icons, strip_button};
use astra::reactive::Signal;
use astra::ui::{Element, EventCx};
use astra::widgets::{Icon, Slider};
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
/// The settings of the brush, from left to right, with a gap after each kind.
const BRUSH: [f32; 7] = [80., 72., 68., 74., 132., 160., 70.];
/// The place of one of them, or of all.
fn brush_at(r: Rect, i: Option<usize>) -> Rect {
    let first = palette(r).0;
    let small = r.width() < 760.;
    let width = |i: usize| match (small, i) {
        (true, 0..=3 | 6) => 28.,
        (true, _) => 74.,
        _ => BRUSH[i],
    };
    let gap = |i: usize| if matches!(i, 1 | 3 | 4 | 5) { 8. } else { 2. };
    let x = |i: usize| (0..i).map(|i| width(i) + gap(i)).sum::<f32>();
    let (left, y) = (first.max.x + 8., first.y());
    match i {
        Some(i) => Rect::from_xywh(left + 3. + x(i), y + 3., width(i), HEIGHT - 6.),
        None => Rect::from_xywh(left, y, x(BRUSH.len()) + 4., HEIGHT),
    }
}
/// The part of a setting of the brush that is a slider, beside its name.
fn slider_at(r: Rect, i: usize) -> Rect {
    let b = brush_at(r, Some(i));
    let name = match (b.width() < 80., i) {
        (true, _) => 0.,
        (_, 4) => 30.,
        _ => 56.,
    };
    Rect::from_xywh(b.x() + name, b.y(), b.width() - name, b.height())
}
/// One of two ways to use the brush.
fn way(name: &'static str, about: &'static str, icon: Icon, of: Signal<bool>, is: bool) -> Element {
    let size = Size::new(60., HEIGHT - 6.);
    let set = move |_: &mut EventCx<'_>| of.set_if_changed(is);
    button(about, icon, name, false, Look::Bare, size, set)
        .on(astra::reactive::memo(move || of.get() == is))
        .tip()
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
                    if t.tool.get() == Tool::Brush {
                        frame(pen, brush_at(r, None));
                        let ink = pen.ink();
                        for (i, name) in [(4, "Size"), (5, "Strength")] {
                            let b = brush_at(r, Some(i));
                            if b.width() >= 80. {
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
    let b = t.brush;
    let reset = button(
        "Take back all that was brushed",
        icons::RESET,
        "Reset",
        false,
        Look::Bare,
        Size::new(60., HEIGHT - 6.),
        move |_| brush::reset(document, None),
    )
    .disabled(astra::reactive::memo(move || !brush::is_used(document)));
    let settings: [Element; 7] = [
        way(
            "Leaves",
            "Brush leaves and blossoms",
            icons::LEAF,
            b.twigs,
            false,
        ),
        way(
            "Twigs",
            "Brush twigs with all on them",
            icons::BRANCH,
            b.twigs,
            true,
        ),
        way("More", "Let more grow (X)", icons::THICK, b.fewer, false),
        way(
            "Fewer",
            "Let fewer grow (X, or hold Alt)",
            icons::THIN,
            b.fewer,
            true,
        ),
        Slider::new("Size of the brush ([ and ])", b.size, SIZES.0..=SIZES.1)
            .precision(0)
            .step(1.)
            .unlabelled()
            .into(),
        Slider::new("How much one stroke does", b.strength, 5.0..=100.)
            .precision(0)
            .step(1.)
            .unit("%")
            .unlabelled()
            .into(),
        reset.tip(),
    ];
    for (i, setting) in settings.into_iter().enumerate() {
        layout = layout.at(
            move |r| {
                if t.tool.get() == Tool::Brush {
                    if matches!(i, 4 | 5) {
                        slider_at(r, i)
                    } else {
                        brush_at(r, Some(i))
                    }
                } else {
                    Rect::from_xywh(r.x(), r.max.y, 0., 0.)
                }
            },
            setting,
        );
    }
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
