//! The panel on the left: generators to add, and whole plants to start from.
use super::design::{At, DOCK, Face, Sizes, look};
use super::document::Document;
use super::parts::{Paint, Pins, Press};
use super::{Panels, close_button, icons};
use astra::layout::Align;
use astra::reactive::signal;
use astra::ui::{Element, EventCx};
use astra::widgets::{Dropdown, Dynamic, Flex, Icon, MenuEntry, ScrollArea, TextField, Tooltip};
use astra::{Color, Rect, Size};
use std::rc::Rc;
use tree_model::Kind;
use tree_model::examples::EXAMPLES;
use tree_model::presets::PRESETS;

/// What the heading of a kind says.
fn heading(kind: Kind) -> &'static str {
    match kind {
        Kind::Tree => "Ground",
        Kind::Branch => "Branches",
        Kind::Vine => "Vines",
        Kind::Frond => "Fronds",
        Kind::Leaf => "Leaves",
        Kind::Blob => "Blobs",
        Kind::Cap => "Caps",
        Kind::Knot => "Knots",
        Kind::Shell => "Shells",
        Kind::Fin => "Fins",
        Kind::Zone => "Zones",
        Kind::Reference => "References",
        Kind::Mesh => "Meshes",
    }
}

pub fn panel(document: Document, panels: Panels, sizes: Sizes) -> Element {
    let query = signal(String::new());
    let list = Dynamic::new(
        move || query.get().trim().to_lowercase(),
        move |query| rows(document, query, sizes),
    );
    Pins::layout()
        .at(
            |r| r,
            Paint::with(move |pen| {
                let r = pen.rect();
                let panel = pen.styles.palette.anchors.surface;
                pen.fill(r, 0., panel);
                let top = Rect::from_xywh(r.x(), r.y(), r.width(), DOCK);
                pen.dock(top, "Library", icons::LIBRARY, 112.);
                let dim = pen.dim();
                let count = PRESETS.len().to_string();
                pen.text_at(
                    At::End,
                    r.max.x - 12.,
                    top.center().y,
                    &count,
                    Face::Small,
                    dim,
                );
            }),
        )
        .at(
            |r| Rect::from_xywh(r.x() + 88., r.y() + 4., 20., 20.),
            close_button("Close the library", panels.library_open),
        )
        .at(
            |r| Rect::from_xywh(r.x() + 8., r.y() + DOCK + 8., r.width() - 16., 26.),
            TextField::new(query)
                .placeholder("Search the library")
                .leading_icon(icons::SEARCH)
                .named("Search the library"),
        )
        .at(
            |r| Rect::new(r.x(), r.y() + 70., r.max.x, r.max.y.max(r.y() + 70.)),
            ScrollArea::new().auto_hide().with(list),
        )
        .build()
}

fn rows(document: Document, query: &str, sizes: Sizes) -> Element {
    let found = |name: &str, about: &str| {
        name.to_lowercase().contains(query) || about.to_lowercase().contains(query)
    };
    let mut out = Vec::new();
    for kind in Kind::ALL {
        let mut presets = (PRESETS.iter().enumerate())
            .filter(|(_, p)| p.kind == kind && found(p.name, p.about))
            .peekable();
        if presets.peek().is_some() {
            out.push(title(heading(kind), look(kind).accent, sizes));
        }
        for (i, p) in presets {
            let look = look(kind);
            out.push(entry(
                p.name,
                p.about,
                (look.icon, look.accent),
                sizes,
                move |_| {
                    document.add(i, None);
                },
            ));
        }
    }
    let mut examples = (EXAMPLES.iter())
        .filter(|e| found(e.name, e.about))
        .peekable();
    if examples.peek().is_some() {
        out.push(title("Whole plants", Color::from_hex(0xA6DC69), sizes));
    }
    for e in examples {
        let tint = Color::from_hex(0xA6DC69);
        out.push(entry(
            e.name,
            e.about,
            (icons::GROUND, tint),
            sizes,
            move |_| {
                document.replace((e.model)(), None);
            },
        ));
    }
    if out.is_empty() {
        out.push(title("Nothing found", Color::from_hex(0x9A9A9A), sizes));
    }
    Flex::column().cross_align(Align::Fill).with(out)
}

fn title(name: &'static str, color: Color, sizes: Sizes) -> Element {
    Pins::layout()
        .height(sizes.tree_row + 4.)
        .at(
            |r| r,
            Paint::with(move |pen| {
                let r = pen.rect();
                let y = r.center().y + 2.;
                let wide = pen.text(r.x() + 12., y, name, Face::Caption, color);
                let rule = pen.tones.rule;
                let x = r.x() + 20. + wide;
                pen.fill(
                    Rect::from_xywh(x, y, (r.max.x - 12. - x).max(0.), 1.),
                    0.,
                    rule,
                );
            }),
        )
        .build()
}

fn entry(
    name: &'static str,
    about: &'static str,
    (icon, tint): (Icon, Color),
    sizes: Sizes,
    action: impl FnMut(&mut EventCx<'_>) + 'static,
) -> Element {
    let press = Press::new(
        name,
        Size::new(100., sizes.tree_row),
        move |pen, state| {
            let r = pen.rect();
            if state.hovered || state.pressed {
                let hover = pen.tones.hover;
                pen.fill(r.inflate(-6., -1.), 3., hover);
            }
            let ink = if state.hovered {
                pen.bright()
            } else {
                pen.ink()
            };
            pen.icon(icon, r.x() + 22., r.center().y, 16., tint);
            pen.fit(
                r.x() + 38.,
                r.center().y,
                r.width() - 50.,
                name,
                Face::Ui,
                ink,
            );
        },
        action,
    );
    Pins::layout()
        .height(sizes.tree_row)
        .at(|r| r, Tooltip::new(about).with(press))
        .build()
}

/// Offers presets in a menu with a search field. `offers` are a place in the table and
/// whatever choosing it hands to `pick`.
pub fn picker<T: Clone + 'static>(
    cx: &mut EventCx<'_>,
    anchor: Rect,
    offers: Vec<(usize, T)>,
    pick: impl Fn(T) + 'static,
) {
    let pick = Rc::new(pick);
    let entries = offers.into_iter().map(|(preset, offer)| {
        let preset = &PRESETS[preset];
        let look = look(preset.kind);
        let pick = pick.clone();
        MenuEntry::item(preset.name, look.icon, move |_| pick(offer.clone())).tint(look.accent)
    });
    Dropdown::new(entries.collect())
        .width(244.)
        .searchable("Search the library", "Nothing found")
        .open_at(cx, anchor);
}
