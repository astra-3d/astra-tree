//! The viewport and the controls that lie on top of it.
use super::design::{At, DOCK, Face, Pen};
use super::document::Document;
use super::parts::{Look, Paint, Pins, Press, button};
use super::viewer::{self, Options};
use super::{Panels, close_button, icons, strip_button, strokes};
use astra::reactive::Signal;
use astra::ui::{Element, EventCx};
use astra::widgets::{Icon, Slider};
use astra::{Color, Point, Rect, Size};

const HEIGHT: f32 = 28.;
const INSET: f32 = 12.;
/// The blocks from left to right: what is shown, the wind, the sun, the camera, and drawing.
const WIDTHS: [f32; 5] = [348., 210., 134., 108., 72.];
const NARROW: [f32; 5] = [124., 120., 0., 32., 32.];
/// What can be done with a limb that was chosen.
const TOOLS: [(&str, Icon, f32); 3] = [
    ("Thinner", icons::THIN, 74.),
    ("Thicker", icons::THICK, 76.),
    ("Delete", icons::TRASH, 70.),
];

/// Whether there is no room for the full texts.
fn narrow(r: Rect) -> bool {
    r.width() < WIDTHS.iter().sum::<f32>() + 4. * 8. + 2. * INSET
}
/// The place of a block over the viewport `r`.
fn block(r: Rect, i: usize) -> Rect {
    let widths = if narrow(r) { NARROW } else { WIDTHS };
    let before = widths[..i].iter().filter(|w| **w > 0.);
    let x: f32 = before.map(|w| w + 8.).sum();
    Rect::from_xywh(r.x() + INSET + x, r.y() + DOCK + INSET, widths[i], HEIGHT)
}
/// The row below the blocks, for the chosen limb.
fn tools(r: Rect) -> Rect {
    let first = block(r, 0);
    let wide = TOOLS.iter().map(|t| t.2 + 2.).sum::<f32>() + 4.;
    Rect::from_xywh(first.x(), first.max.y + 8., wide, HEIGHT)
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
/// A button of the row for the chosen limb.
fn tool(i: usize, document: Document, options: Options) -> Element {
    let (name, icon, wide) = TOOLS[i];
    let s = options.strokes;
    let act = move |_: &mut EventCx<'_>| match i {
        0 => strokes::thicken(document, s, 1. / strokes::THICKER),
        1 => strokes::thicken(document, s, strokes::THICKER),
        _ => strokes::remove(document, s),
    };
    let size = Size::new(wide, HEIGHT - 6.);
    button(name, icon, name, false, Look::Bare, size, act).into()
}

pub fn viewport(document: Document, options: Options, panels: Panels) -> Element {
    let s = options.strokes;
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
            strokes::overlay(document, options),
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
                for i in [0, 1, 2, 4] {
                    let b = block(r, i);
                    if i == 2 && narrow(r) {
                        continue;
                    }
                    frame(pen, b);
                }
                if s.on.get() {
                    say(pen, r, &strokes::hint(document, s));
                    if s.picked(document).is_some() {
                        frame(pen, tools(r));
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
    let draw = button(
        "Draw limbs with the pointer",
        icons::PENCIL,
        "Draw",
        false,
        Look::Bare,
        Size::new(66., HEIGHT - 6.),
        move |_| strokes::toggle(options),
    )
    .on(s.on);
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
        .at(|r| block(r, 3), camera.tip())
        .at(|r| block(r, 4).inflate(-3., -3.), draw.tip());
    for i in 0..TOOLS.len() {
        layout = layout.at(
            move |r| {
                if s.picked(document).is_none() {
                    return Rect::from_xywh(r.x(), r.max.y, 0., 0.);
                }
                let row = tools(r);
                let x: f32 = TOOLS[..i].iter().map(|t| t.2 + 2.).sum();
                Rect::from_xywh(row.x() + 3. + x, row.y() + 3., TOOLS[i].2, HEIGHT - 6.)
            },
            tool(i, document, options),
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
