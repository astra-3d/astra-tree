//! Whole plants to start from, as pictures in the library.
use super::design::{At, Face};
use super::document::Document;
use super::parts::{Paint, Pins, Press};
use super::pictures::{PICTURES, SIDE};
use astra::layout::Align;
use astra::reactive::{Signal, memo};
use astra::render::GpuLayer;
use astra::ui::Element;
use astra::widgets::{Flex, Tooltip};
use astra::{Color, Rect, Size};
use std::cell::RefCell;
use std::collections::BTreeMap;
use tree_model::examples::{EXAMPLES, Example, Group};

/// What is shown: one group, or all of them.
pub type Shown = Signal<Option<Group>>;

/// The least width of a tile, and the room around them.
const LEAST: f32 = 84.;
const ROOM: f32 = 6.;
const NAME: f32 = 26.;
/// Height and gap of the buttons for the groups, and how many are beside each other.
const CHIP: f32 = 22.;
const BESIDE: usize = 4;

/// The file name of an example without its ending.
pub fn file(name: &str) -> String {
    name.to_lowercase().replace([' ', '-'], "_")
}
/// The picture of an example, unpacked when it is first seen.
fn picture(name: &'static str) -> Option<GpuLayer> {
    thread_local! {
        static SEEN: RefCell<BTreeMap<&'static str, GpuLayer>> = const { RefCell::new(BTreeMap::new()) };
    }
    SEEN.with_borrow_mut(|seen| {
        if let Some(layer) = seen.get(name) {
            return Some(layer.clone());
        }
        let file = file(name);
        let (_, bytes) = PICTURES.iter().find(|p| p.0 == file)?;
        let pixels = tree_texture::unpack(bytes);
        let pixels: Vec<Color> = (pixels.iter())
            .map(|[r, g, b, _]| Color::from_rgb8(*r, *g, *b))
            .collect();
        let layer = GpuLayer::from_pixels(SIDE, SIDE, &pixels);
        seen.insert(name, layer.clone());
        Some(layer)
    })
}

/// The plants that fit a search in small letters, or are in the group that is shown.
pub fn found(query: &str, group: Option<Group>) -> Vec<&'static Example> {
    let fits = |text: &str| text.to_lowercase().contains(query);
    let found = |e: &&Example| {
        // Someone who searches means all of them.
        let here = !query.is_empty() || group.is_none_or(|g| g == e.group);
        here && (fits(e.name) || fits(e.about) || fits(e.group.name()))
    };
    let mut all: Vec<_> = EXAMPLES.iter().filter(found).collect();
    // Trees beside trees. The order in the table is that in which they were made.
    all.sort_by_key(|e| Group::ALL.iter().position(|g| *g == e.group));
    all
}

/// The buttons for the groups, and below them all plants that are found. `width` is the one of
/// the panel.
pub fn gallery(document: Document, query: &str, shown: Shown, width: Signal<f32>) -> Element {
    let found = found(query, shown.get());
    let mut out = vec![chips(shown)];
    if found.is_empty() {
        out.push(super::library::nothing(26.));
    } else {
        out.push(tiles(document, found, width));
    }
    Flex::column().cross_align(Align::Fill).with(out)
}

fn chips(shown: Shown) -> Element {
    let all = std::iter::once(None).chain(Group::ALL.map(Some));
    let lines = (Group::ALL.len() + 1).div_ceil(BESIDE) as f32;
    let mut out = Pins::layout().height(lines * (CHIP + 4.) + ROOM);
    for (i, group) in all.enumerate() {
        let name = group.map_or("All", Group::name);
        let spot = move |r: Rect| {
            let wide = (r.width() - 2. * ROOM - 3. * (BESIDE as f32 - 1.)) / BESIDE as f32;
            let (x, y) = ((i % BESIDE) as f32, (i / BESIDE) as f32);
            Rect::from_xywh(
                r.x() + ROOM + x * (wide + 3.),
                r.y() + 2. + y * (CHIP + 4.),
                wide.max(0.),
                CHIP,
            )
        };
        let chip = Press::new(
            format!("Show {}", name.to_lowercase()),
            Size::new(50., CHIP),
            move |pen, state| {
                let r = pen.rect();
                let t = pen.tones;
                let (fill, ink) = match (state.on, state.hovered) {
                    (true, _) => (t.toggled, pen.bright()),
                    (_, true) => (t.hover, pen.bright()),
                    _ => (t.button, pen.ink()),
                };
                let edge = if state.on { t.accent_text } else { t.rule };
                pen.frame(r, CHIP / 2., fill, edge);
                pen.text_at(
                    At::Middle,
                    r.center().x,
                    r.center().y,
                    name,
                    Face::Small,
                    ink,
                );
            },
            move |_| shown.set_if_changed(group),
        )
        .on(memo(move || shown.get() == group));
        out = out.at(spot, chip);
    }
    out.build()
}

/// Tiles beside each other in a panel of this width, and the width of each.
fn columns(width: f32) -> (usize, f32) {
    let free = width - ROOM;
    let count = ((free / (LEAST + ROOM)) as usize).max(1);
    (count, (free / count as f32 - ROOM).max(0.))
}

fn tiles(document: Document, all: Vec<&'static Example>, width: Signal<f32>) -> Element {
    let count = all.len();
    let mut out = Pins::layout().tall(move || {
        let (columns, wide) = columns(width.get());
        count.div_ceil(columns) as f32 * (wide + NAME + ROOM) + 2. * ROOM
    });
    for (i, e) in all.into_iter().enumerate() {
        let spot = move |r: Rect| {
            let (columns, wide) = columns(r.width());
            let (x, y) = ((i % columns) as f32, (i / columns) as f32);
            Rect::from_xywh(
                r.x() + ROOM + x * (wide + ROOM),
                r.y() + ROOM + y * (wide + NAME + ROOM),
                wide,
                wide + NAME,
            )
        };
        out = out.at(spot, tile(document, e));
    }
    out.build()
}

fn tile(document: Document, e: &'static Example) -> Element {
    let open = memo(move || document.model.with(|m| m.name == e.name));
    let press = Press::new(
        e.name,
        Size::new(LEAST, LEAST + NAME),
        move |pen, state| {
            let r = pen.rect();
            let t = pen.tones;
            let (fill, edge, ink) = match (state.on, state.hovered) {
                (true, _) => (t.toggled, t.accent_text, pen.bright()),
                (_, true) => (t.hover, t.line, pen.bright()),
                _ => (t.button, t.rule, pen.ink()),
            };
            pen.frame(r, 5., fill, edge);
            let side = r.width() - 4.;
            let place = Rect::from_xywh(r.x() + 2., r.y() + 2., side, side);
            if let Some(layer) = picture(e.name) {
                pen.cx.list().layer(place, layer);
            }
            let y = r.max.y - NAME / 2. - 0.5;
            pen.text_at(At::Middle, r.center().x, y, e.name, Face::Caption, ink);
        },
        move |_| document.replace((e.model)(), None),
    )
    .on(open);
    Tooltip::new(e.about).with(press)
}

/// Two buttons as one strip: whole plants, or the parts to build them from.
pub fn tabs(plants: Signal<bool>) -> Element {
    let mut out = Pins::layout().at(
        |r| r,
        Paint::with(|pen| {
            let (r, t) = (pen.rect(), pen.tones);
            pen.frame(r, 4., t.recess, t.rule);
        }),
    );
    for (i, (name, about, is)) in [
        ("Plants", "Whole plants to start from", true),
        ("Parts", "Parts to build a plant from", false),
    ]
    .into_iter()
    .enumerate()
    {
        let press = Press::new(
            about,
            Size::new(80., 22.),
            move |pen, state| {
                let r = pen.rect();
                let t = pen.tones;
                if state.on {
                    pen.fill(r, 3., t.toggled);
                } else if state.hovered {
                    pen.fill(r, 3., t.hover);
                }
                let ink = if state.on { pen.bright() } else { pen.ink() };
                let (x, y) = (r.center().x, r.center().y);
                pen.text_at(At::Middle, x, y, name, Face::Button, ink);
            },
            move |_| plants.set_if_changed(is),
        )
        .on(memo(move || plants.get() == is));
        let spot = move |r: Rect| {
            let half = r.width() / 2.;
            Rect::from_xywh(r.x() + half * i as f32, r.y(), half, r.height()).inflate(-2., -2.)
        };
        out = out.at(spot, press);
    }
    out.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new example needs a picture: see `tools/prepare_portraits.py`.
    #[test]
    fn every_example_has_a_picture() {
        assert_eq!(PICTURES.len(), EXAMPLES.len());
        for e in &EXAMPLES {
            let file = file(e.name);
            let found = PICTURES.iter().find(|p| p.0 == file);
            let (_, bytes) = found.unwrap_or_else(|| panic!("{} has no picture", e.name));
            let pixels = tree_texture::unpack(bytes).len();
            assert_eq!(pixels, (SIDE * SIDE) as usize);
        }
    }

    #[test]
    fn plants_are_found_by_group_and_name() {
        assert_eq!(found("", None).len(), EXAMPLES.len());
        for group in Group::ALL {
            let all = found("", Some(group));
            assert!(all.len() >= 4 && all.iter().all(|e| e.group == group));
        }
        // A search looks in all groups.
        let names: Vec<_> = (found("maple", Some(Group::Flowers)).iter())
            .map(|e| e.name)
            .collect();
        assert_eq!(names, ["Game maple", "Red maple"]);
        assert!(found("no such plant", None).is_empty());
    }

    #[test]
    fn tiles_fill_the_panel() {
        for width in [150., 200., 248., 480.] {
            let (count, wide) = columns(width);
            let all = count as f32 * (wide + ROOM) + ROOM;
            assert!((all - width).abs() < 0.01, "{width}: {all}");
            assert!(count > 1 && wide > 60. || width < 190.);
        }
    }
}
