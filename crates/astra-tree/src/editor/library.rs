//! The panel on the left: generators to add, and whole plants to start from.
use super::design::{Appearance, At, DOCK, Face, Sizes, look};
use super::document::Document;
use super::parts::{Folds, Paint, Pins, Press, fold};
use super::{Panels, close_button, gallery, icons, materials};
use astra::layout::Align;
use astra::reactive::signal;
use astra::ui::{Element, EventCx};
use astra::widgets::{Dropdown, Dynamic, Flex, MenuEntry, ScrollArea, TextField, Tooltip};
use astra::{Color, Rect, Size};
use std::collections::BTreeSet;
use std::rc::Rc;
use tree_model::Kind;
use tree_model::examples::EXAMPLES;
use tree_model::presets::PRESETS;

/// Groups that are open at first: what most plants begin with.
const OPEN: [Kind; 2] = [Kind::Branch, Kind::Leaf];
/// Tiles beside each other, their height, and the room around them.
const COLUMNS: usize = 2;
const TILE: f32 = 28.;
const ROOM: f32 = 4.;

/// What the heading of a kind says.
fn heading(kind: Kind) -> &'static str {
    match kind {
        Kind::Tree => "Ground",
        Kind::Branch => "Branches",
        Kind::Vine => "Vines",
        Kind::Frond => "Fronds",
        Kind::Leaf => "Leaves",
        Kind::Blob => "Blobs",
        Kind::Canopy => "Canopies",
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
    let shut = Kind::ALL.into_iter().filter(|k| !OPEN.contains(k));
    let folded: Folds = signal(shut.map(heading).collect());
    let shown: gallery::Shown = signal(None);
    let plants = signal(true);
    // While a material is open, the library has its nodes instead.
    let nodes = move || document.open.get().is_some();
    let small = move || query.get().trim().to_lowercase();
    let list = Dynamic::new(
        move || {
            let gallery = (plants.get() && !nodes()).then(|| shown.get());
            (small(), folded.get(), nodes(), gallery)
        },
        move |(query, folds, nodes, gallery)| match gallery {
            Some(_) => gallery::gallery(document, query, shown, panels.library),
            None => groups(document, query, (folded, folds), *nodes, sizes),
        },
    );
    let top = move |r: Rect| r.y() + DOCK + 8. + if nodes() { 0. } else { 34. };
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
                let count = if nodes() {
                    let all: usize = materials::GROUPS.iter().map(|g| g.1.len()).sum();
                    all.to_string()
                } else if plants.get() {
                    let found = gallery::found(&small(), shown.get()).len();
                    format!("{found} of {}", EXAMPLES.len())
                } else {
                    PRESETS.len().to_string()
                };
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
            move |r| {
                if nodes() {
                    return Rect::from_xywh(r.x(), r.max.y, 0., 0.);
                }
                Rect::from_xywh(r.x() + 8., r.y() + DOCK + 8., r.width() - 16., 26.)
            },
            gallery::tabs(plants),
        )
        .at(
            move |r| Rect::from_xywh(r.x() + 8., top(r), r.width() - 16., 26.),
            TextField::new(query)
                .placeholder("Search the library")
                .leading_icon(icons::SEARCH)
                .named("Search the library"),
        )
        .at(
            move |r| {
                let y = top(r) + 34.;
                Rect::new(r.x(), y, r.max.x, r.max.y.max(y))
            },
            ScrollArea::new().auto_hide().with(list),
        )
        .build()
}

/// Everything that fits the search, in groups that fold. While someone searches, all of them
/// are open. With `nodes`, it is those of materials.
fn groups(
    document: Document,
    query: &str,
    (folded, folds): (Folds, &BTreeSet<&'static str>),
    nodes: bool,
    sizes: Sizes,
) -> Element {
    let found = |name: &str, about: &str| {
        name.to_lowercase().contains(query) || about.to_lowercase().contains(query)
    };
    let mut out = Vec::new();
    let mut group = |title, icon, tint, tiles: Vec<Element>| {
        if tiles.is_empty() {
            return;
        }
        let open = !query.is_empty() || !folds.contains(title);
        let mark = Some((icon, tint, tiles.len()));
        out.push(fold(title, mark, open, folded, sizes.section));
        if open {
            out.push(grid(tiles));
        }
    };
    for (title, steps) in materials::GROUPS.iter().filter(|_| nodes) {
        let look = materials::look(steps[0]);
        let steps = steps.iter().filter(|s| found(s.name(), s.about()));
        let tiles = steps.map(|&step| {
            tile(
                step.name(),
                step.about(),
                materials::look(step).accent,
                move |_| {
                    document.add_step(step);
                },
            )
        });
        group(title, look.icon, look.accent, tiles.collect());
    }
    for kind in Kind::ALL.into_iter().filter(|_| !nodes) {
        let look = look(kind);
        let presets = (PRESETS.iter().enumerate())
            .filter(|(_, p)| p.kind == kind && found(p.name, p.about))
            .map(|(i, p)| {
                tile(p.name, p.about, look.accent, move |_| {
                    document.add(i, None);
                })
            });
        group(heading(kind), look.icon, look.accent, presets.collect());
    }
    if out.is_empty() {
        out.push(nothing(sizes.section));
    }
    Flex::column().cross_align(Align::Fill).with(out)
}

/// Tiles in columns of the same width.
fn grid(tiles: Vec<Element>) -> Element {
    let lines = tiles.len().div_ceil(COLUMNS) as f32;
    let mut out = Pins::layout().height(lines * (TILE + ROOM) + 3. * ROOM);
    for (i, tile) in tiles.into_iter().enumerate() {
        let (column, line) = ((i % COLUMNS) as f32, (i / COLUMNS) as f32);
        let spot = move |r: Rect| {
            let columns = COLUMNS as f32;
            let free = r.width() - 4. * ROOM - (columns - 1.) * ROOM;
            let wide = (free / columns).max(0.);
            let x = r.x() + 2. * ROOM + column * (wide + ROOM);
            Rect::from_xywh(x, r.y() + 2. * ROOM + line * (TILE + ROOM), wide, TILE)
        };
        out = out.at(spot, tile);
    }
    out.build()
}

pub fn nothing(height: f32) -> Element {
    Pins::layout()
        .height(height)
        .at(
            |r| r,
            Paint::with(|pen| {
                let (r, dim) = (pen.rect(), pen.dim());
                pen.text(r.x() + 12., r.center().y, "Nothing found", Face::Ui, dim);
            }),
        )
        .build()
}

fn tile(
    name: &'static str,
    about: &'static str,
    tint: Color,
    action: impl FnMut(&mut EventCx<'_>) + 'static,
) -> Element {
    let press = Press::new(
        name,
        Size::new(100., TILE),
        move |pen, state| {
            let r = pen.rect();
            let t = pen.tones;
            let (fill, edge, ink) = match (state.pressed, state.hovered) {
                (true, _) => (t.pressed, tint, pen.bright()),
                (_, true) => (t.hover, tint, pen.bright()),
                _ => (t.button, t.rule, pen.ink()),
            };
            pen.frame(r, 3., fill, edge);
            let room = r.width() - 10.;
            pen.fit(r.x() + 7., r.center().y, room, name, Face::Ui, ink);
        },
        action,
    );
    // The name as well, as it may be cut in a narrow window.
    Tooltip::new(format!("{name}: {about}")).with(press)
}

/// Offers things in a menu with a search field. `offers` are a name, how it looks, and whatever
/// choosing it hands to `pick`.
pub fn picker<T: Clone + 'static>(
    cx: &mut EventCx<'_>,
    anchor: Rect,
    offers: impl Iterator<Item = (&'static str, Appearance, T)>,
    search: &'static str,
    pick: impl Fn(T) + 'static,
) {
    let pick = Rc::new(pick);
    let entries = offers.map(|(name, look, offer)| {
        let pick = pick.clone();
        MenuEntry::item(name, look.icon, move |_| pick(offer.clone())).tint(look.accent)
    });
    Dropdown::new(entries.collect())
        .width(244.)
        .searchable(search, "Nothing found")
        .open_at(cx, anchor);
}

#[cfg(test)]
mod tests {
    use super::super::design::WIDE;
    use super::*;
    use astra::ui::{InputEvent, Ui};
    use astra::{Point, PointerButton};
    use std::time::Duration;

    #[test]
    fn groups_fold_and_tiles_add() {
        let document = Document::new((EXAMPLES[0].model)());
        let folded: Folds = signal([heading(Kind::Vine)].into());
        let query = signal(String::new());
        let list = Dynamic::new(
            move || (query.get(), folded.get()),
            move |(query, folds)| groups(document, query, (folded, folds), false, WIDE),
        );
        let mut ui = Ui::new(astra::text::FontSystem::new(), list);
        ui.set_size(Size::new(248., 900.));
        let mut click = |x, y| {
            ui.frame(Duration::ZERO);
            ui.handle_input(InputEvent::PointerMove(Point::new(x, y)));
            for pressed in [true, false] {
                ui.handle_input(InputEvent::PointerButton {
                    button: PointerButton::Primary,
                    pressed,
                });
                ui.frame(Duration::ZERO);
            }
        };
        let last = || {
            document
                .model
                .with(|m| m.generators().last().unwrap().name.clone())
        };
        let (head, first) = (WIDE.section * 0.5, WIDE.section + 2. * ROOM + TILE * 0.5);
        click(60., first);
        assert_eq!(last(), "Trunk");
        click(190., first);
        assert_eq!(last(), "Rough trunk", "in the second column");
        // The branches fold, so the heads of vines and fronds move up.
        click(60., head);
        assert!(folded.with(|f| f.contains("Branches")));
        click(60., head + WIDE.section);
        assert!(folded.with(|f| !f.contains("Vines")));
        // What is found shows also in folded groups.
        folded.update(|f| {
            f.insert("Leaves");
        });
        query.set("ivy".into());
        let count = || document.model.with(|m| m.generators().len());
        let before = count();
        click(60., first);
        assert_eq!((count(), last()), (before + 1, "Ivy leaves".into()));
    }
}
