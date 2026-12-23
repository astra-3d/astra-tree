//! The panel on the right: everything that can be set on the selected generator.
use super::design::{DOCK, Face, Sizes, look};
use super::document::Document;
use super::parts::{Folds, Paint, Pins, Press, fold};
use super::{Panels, close_button, icons, materials, strip_button};
use astra::layout::Align;
use astra::nodegraph::Edit;
use astra::reactive::{Memo, Signal, effect, memo, signal, untrack};
use astra::ui::{Element, EventCx};
use astra::widgets::{
    ColorPicker, ComboBox, Curve as Plot, CurveEditor, Dynamic, Flex, Icon, NumberField,
    ScrollArea, Slider, TextField,
};
use astra::{Color, Insets, Point, Rect, Size};
use std::collections::BTreeSet;
use tree_model::properties::{Holds, Property, properties};
use tree_model::{Curve, Generator, GeneratorId, Kind, Setting, Value};

/// Height of the head with the name and of the row of actions.
pub const HEAD: f32 = 52.;
pub const TOOLS: f32 = 32.;

/// Which curve of a property is open.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Which {
    Across,
    Along,
}
type Open = Signal<BTreeSet<(&'static str, Which)>>;

pub fn panel(document: Document, panels: Panels, sizes: Sizes) -> Element {
    // Sections about the surface are long, and most are fine as they are.
    let folded: Folds = signal(BTreeSet::new());
    let open: Open = signal(BTreeSet::new());
    let content = Dynamic::new(
        move || {
            (
                document.selected(),
                document.round.get(),
                folded.get(),
                open.get(),
                (document.open.get(), document.picked.get()),
            )
        },
        move |(id, _, folds, curves, (material, _))| {
            if let Some(material) = material {
                return materials::sheet(document, *material, sizes);
            }
            let generator =
                id.and_then(|id| untrack(|| document.model.with(|m| m.generator(id).cloned())));
            generator.map_or_else(
                || note("Select one generator to see its settings."),
                |g| sheet(document, &g, (folded, folds), (open, curves), sizes),
            )
        },
    );
    let head = Dynamic::new(
        move || {
            (
                document.selected(),
                document.round.get(),
                document.open.get(),
            )
        },
        move |(id, _, material)| {
            if let Some(material) = material {
                return materials::about(document, *material);
            }
            let generator =
                id.and_then(|id| untrack(|| document.model.with(|m| m.generator(id).cloned())));
            generator.map_or_else(|| Paint::with(|_| {}), |g| about(document, &g))
        },
    );
    Pins::layout()
        .at(
            |r| r,
            Paint::with(|pen| {
                let r = pen.rect();
                let panel = pen.styles.palette.anchors.surface;
                pen.fill(r, 0., panel);
                let strip = Rect::from_xywh(r.x(), r.y(), r.width(), DOCK);
                pen.dock(strip, "Details", icons::DETAILS, 118.);
            }),
        )
        .at(
            |r| Rect::from_xywh(r.x() + 94., r.y() + 4., 20., 20.),
            close_button("Close the details", panels.details_open),
        )
        .at(
            |r| Rect::from_xywh(r.x(), r.y() + DOCK, r.width(), HEAD + TOOLS),
            head,
        )
        .at(
            |r| {
                let top = r.y() + DOCK + HEAD + TOOLS + 8.;
                Rect::new(r.x(), top, r.max.x, r.max.y.max(top))
            },
            ScrollArea::new().auto_hide().with(content),
        )
        .build()
}

pub fn note(text: &'static str) -> Element {
    Pins::layout()
        .height(40.)
        .at(
            |r| r,
            Paint::with(move |pen| {
                let r = pen.rect();
                let dim = pen.dim();
                pen.text(r.x() + 14., r.center().y, text, Face::Ui, dim);
            }),
        )
        .build()
}

/// The name and the kind of a generator, over what can be done with it as a whole.
fn about(document: Document, g: &Generator) -> Element {
    let (id, kind, hidden) = (g.id, g.kind, g.hidden);
    let root = g.parent.is_none();
    let name = signal(g.name.clone());
    let only = move || [u64::from(id.0)].into();
    type Tool = (&'static str, Icon, Box<dyn FnMut()>);
    let mut tools: Vec<Tool> = vec![
        (
            if hidden {
                "Show its parts"
            } else {
                "Hide its parts"
            },
            if hidden { icons::EYE_OFF } else { icons::EYE },
            Box::new(move || document.toggle(id)),
        ),
        (
            "Other parts in the same style",
            icons::DICE,
            Box::new(move || document.reseed((!root).then_some(id))),
        ),
    ];
    if !root {
        tools.push((
            "Duplicate with everything on it",
            icons::BACKUP,
            Box::new(move || document.apply(Edit::Duplicate(only()))),
        ));
        tools.push((
            "Delete with everything on it",
            icons::TRASH,
            Box::new(move || document.apply(Edit::Delete(only()))),
        ));
    }
    let count = tools.len() as f32;
    let mut top = Pins::layout()
        .at(
            |r| r,
            Paint::with(move |pen| {
                let r = pen.rect();
                let look = look(kind);
                let (x, m) = (r.x(), r.y() + HEAD / 2.);
                let (bright, recess) = (pen.bright(), pen.tones.recess);
                pen.fill(Rect::from_xywh(x + 12., m - 15., 30., 30.), 4., look.title);
                pen.icon(look.icon, x + 27., m, 20., bright);
                let bar = Rect::from_xywh(x + 8., r.y() + HEAD, r.width() - 16., TOOLS);
                pen.fill(bar, 3., recess);
                // How many parts it made.
                let made = document.grown.with(|grown| {
                    let place = document
                        .model
                        .with(|m| m.generators().iter().position(|g| g.id == id))?;
                    grown.as_ref()?.counts.get(place).copied()
                });
                let text = match (root, made) {
                    (true, _) | (_, None) => kind.name().to_string(),
                    // Its parts count as those of what it repeats.
                    _ if kind == Kind::Reference => kind.name().to_string(),
                    (_, Some(1)) => format!("{}, 1 part", kind.name()),
                    (_, Some(n)) => format!("{}, {} parts", kind.name(), grouped(n)),
                };
                let room = bar.width() - 24. - count * 30.;
                pen.fit(
                    bar.x() + 10.,
                    bar.center().y,
                    room,
                    &text,
                    Face::Small,
                    look.accent,
                );
            }),
        )
        .at(
            |r| Rect::from_xywh(r.x() + 52., r.y() + 13., r.width() - 60., 26.),
            TextField::new(name)
                .on_submit(move |text| document.rename(id, text))
                .named("Name of the generator"),
        );
    for (i, (name, icon, mut action)) in tools.into_iter().enumerate() {
        top = top.at(
            move |r| {
                let x = r.max.x - 12. - (count - i as f32) * 30.;
                Rect::from_xywh(x, r.y() + HEAD + 5., 22., 22.)
            },
            strip_button(name, icon, move |_| action()),
        );
    }
    top.build()
}

/// A number with narrow gaps between thousands.
pub fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    out
}

/// All settings in their sections.
fn sheet(
    document: Document,
    g: &Generator,
    (folded, folds): (Folds, &BTreeSet<&'static str>),
    (open, curves): (Open, &BTreeSet<(&'static str, Which)>),
    sizes: Sizes,
) -> Element {
    let worn = g.material.filter(|_| g.can_wear());
    let worn = untrack(|| document.model.with(|m| m.material(worn?).cloned()));
    // A section can be in two tables, so they are gathered by name first.
    let mut sections: Vec<(&'static str, Vec<&'static Property>)> = Vec::new();
    for p in properties(g.kind) {
        if p.only
            .is_some_and(|(key, names)| !names.contains(&g.choice(key)))
        {
            continue;
        }
        if worn.as_ref().is_some_and(|m| m.replaces(g.kind, p.key)) {
            continue;
        }
        match sections.iter_mut().find(|s| s.0 == p.group) {
            Some(section) => section.1.push(p),
            None => sections.push((p.group, vec![p])),
        }
    }
    let mut out: Vec<Element> = Vec::new();
    if g.kind == Kind::Reference {
        out.push(target(document, g, sizes));
    }
    if g.kind == Kind::Mesh {
        out.push(form(document, g, sizes));
    }
    if g.can_wear() {
        out.push(materials::worn(document, g, sizes));
    }
    if !g.drawn.is_empty() {
        out.push(drawn(document, g, sizes));
    }
    if !g.brushed.is_empty() {
        out.push(brushed(document, g, sizes));
    }
    if !g.stamped.is_empty() {
        out.push(stamped(document, g, sizes));
    }
    for (title, items) in sections {
        let shown = !folds.contains(title);
        out.push(fold(title, None, shown, folded, sizes.section));
        if !shown {
            continue;
        }
        let mut rows = Vec::new();
        for p in items {
            rows.push(row(document, g, p, open, sizes));
            if p.key == "texture" && g.choice(p.key) == "own" {
                rows.push(picture(document, g, sizes));
            }
            for which in [Which::Across, Which::Along] {
                if curves.contains(&(p.key, which)) {
                    rows.extend(plot(document, g, p, which));
                }
            }
            if matches!(p.holds, Holds::Color(_)) {
                rows.push(color(document, g, p));
            }
        }
        out.push(
            Flex::column()
                .cross_align(Align::Fill)
                .padding(Insets::symmetric(0., 2.))
                .with(rows),
        );
    }
    Flex::column().cross_align(Align::Fill).with(out)
}

/// The file that a mesh came from, and a button for another.
fn form(document: Document, g: &Generator, sizes: Sizes) -> Element {
    let id = g.id;
    let name = g.form.as_ref().map(|f| f.name.clone());
    let name = name.unwrap_or_else(|| "Choose an OBJ file…".into());
    let ask = move |cx: &mut EventCx<'_>| super::files::import(cx, document, id);
    from_file("Mesh", "Choose a mesh from a file", name, ask, sizes)
}
/// The same for a picture of bark or a leaf.
fn picture(document: Document, g: &Generator, sizes: Sizes) -> Element {
    let id = g.id;
    let name = g.picture.as_ref().map(|p| p.name().to_string());
    let name = name.unwrap_or_else(|| "Choose a picture…".into());
    let about = if g.takes_picture() == Some(true) {
        "Choose a PNG of one leaf, stalk down, with nothing around it"
    } else {
        "Choose a PNG or JPEG of bark that repeats"
    };
    let ask = move |cx: &mut EventCx<'_>| super::files::picture(cx, document, id);
    from_file("Picture", about, name, ask, sizes)
}
/// How many limbs were drawn, and a button that lets them grow by chance again.
fn drawn(document: Document, g: &Generator, sizes: Sizes) -> Element {
    let id = g.id;
    let name = match g.drawn.len() {
        1 => "1 limb. Click to remove".to_string(),
        n => format!("{n} limbs. Click to remove"),
    };
    let about = "These limbs were drawn, so count, angle and length do nothing. Without them, limbs grow by chance";
    from_file(
        "Drawn",
        about,
        name,
        move |_| document.forget_drawn(id),
        sizes,
    )
}
/// How often the brush was used, and a button that takes it back.
fn brushed(document: Document, g: &Generator, sizes: Sizes) -> Element {
    let id = g.id;
    let name = match g.brushed.len() {
        1 => "1 place. Click to reset".to_string(),
        n => format!("{n} places. Click to reset"),
    };
    let about = "The brush changed them in some places";
    let reset = move |_: &mut EventCx<'_>| super::brush::reset(document, Some(id));
    from_file("Brushed", about, name, reset, sizes)
}
/// How many were stamped, and a button that takes them away.
fn stamped(document: Document, g: &Generator, sizes: Sizes) -> Element {
    let id = g.id;
    let name = match g.stamped.len() {
        1 => "1 part. Click to remove".to_string(),
        n => format!("{n} parts. Click to remove"),
    };
    let about = "Parts that were put on the bark by hand";
    let reset = move |_: &mut EventCx<'_>| super::stamp::clear(document, id);
    from_file("Stamped", about, name, reset, sizes)
}
/// A button with the name of a file, which asks for another.
fn from_file(
    label: &'static str,
    about: &'static str,
    name: String,
    ask: impl Fn(&mut EventCx<'_>) + 'static,
    sizes: Sizes,
) -> Element {
    let button = Press::new(
        about,
        Size::new(100., 22.),
        move |pen, state| {
            let r = pen.rect();
            let (fill, edge) = (pen.tones.recess, pen.styles.palette.field_border);
            let fill = if state.hovered { pen.tones.hover } else { fill };
            pen.frame(r, 3., fill, edge);
            let ink = pen.ink();
            let room = r.width() - 16.;
            pen.fit(r.x() + 8., r.center().y, room, &name, Face::Ui, ink);
        },
        ask,
    );
    labelled(label, button.tip(), sizes)
}

/// What a reference repeats.
fn target(document: Document, g: &Generator, sizes: Sizes) -> Element {
    let id = g.id;
    let targets = document.targets(id);
    let now = targets.iter().position(|t| Some(t.0) == g.target);
    let value = signal(now.map_or(0, |i| i + 1));
    let mut names = vec!["Nothing".to_string()];
    names.extend(targets.iter().map(|t| t.1.clone()));
    let mut started = false;
    effect(move || {
        let to = value.get().checked_sub(1).and_then(|i| targets.get(i));
        let to = to.map(|t| t.0);
        if std::mem::replace(&mut started, true) {
            untrack(|| document.refer(id, to));
        }
    });
    let choice = ComboBox::new(names, value).named("What it repeats");
    labelled("Repeats", choice, sizes)
}

/// A line above all sections.
pub fn labelled(name: &'static str, editor: impl Into<Element>, sizes: Sizes) -> Element {
    Pins::layout()
        .height(sizes.row + 8.)
        .at(
            |r| r,
            Paint::with(move |pen| {
                let r = pen.rect();
                let ink = pen.ink();
                pen.text(r.x() + 14., r.center().y, name, Face::Ui, ink);
            }),
        )
        .at(
            move |r| {
                let x = split(r, sizes) + 8.;
                Rect::from_xywh(x, r.center().y - 11., r.max.x - 26. - x, 22.)
            },
            editor,
        )
        .build()
}

/// Keeps a setting equal to what `read` makes of the signals in it.
fn keep(
    document: Document,
    id: GeneratorId,
    key: &'static str,
    read: impl Fn() -> Box<dyn FnOnce(&mut Setting)> + 'static,
) {
    // The first time only finds out what it depends on.
    let mut started = false;
    effect(move || {
        let change = read();
        if std::mem::replace(&mut started, true) {
            untrack(|| document.set(id, key, change));
        }
    });
}

/// Where the editors of a line start.
pub fn split(r: Rect, sizes: Sizes) -> f32 {
    r.x() + (sizes.label - 40.).min(r.width() * 0.4).round()
}
const VARIANCE: f32 = 46.;
const BUTTON: f32 = 18.;

/// A property with its name at the left, then its editors, its curves, and a button that puts
/// the default back when it was changed.
fn row(
    document: Document,
    g: &Generator,
    p: &'static Property,
    open: Open,
    sizes: Sizes,
) -> Element {
    let id = g.id;
    let key = p.key;
    // Room at the right for the button that resets, and for two that open curves.
    let curves = [
        p.across.then_some((Which::Across, "over the parent")),
        p.along.map(|_| (Which::Along, "from base to tip")),
    ];
    let buttons = curves.iter().flatten().count() as f32 * BUTTON;
    let varies = p.varies;
    let has_curves = matches!(p.holds, Holds::Number { .. });
    let taken = 26.
        + if has_curves {
            2. * BUTTON + VARIANCE + 6.
        } else {
            0.
        };
    let editor: Element = match p.holds {
        Holds::Number {
            range,
            decimals,
            unit,
            ..
        } => {
            let value = signal(f64::from(g.number(key)));
            keep(document, id, key, move || {
                let v = value.get() as f32;
                Box::new(move |s| s.value = Some(Value::Number(v)))
            });
            let step = 0.1_f64.powi(decimals as i32);
            Slider::new(p.label, value, f64::from(range.0)..=f64::from(range.1))
                .precision(decimals)
                .step(step)
                .unit(unit)
                .unlabelled()
                .into()
        }
        Holds::Choice(names) => {
            let now = names.iter().position(|n| *n == g.choice(key));
            let value = signal(now.unwrap_or(0));
            let mut started = false;
            effect(move || {
                let name = names[value.get().min(names.len() - 1)];
                if std::mem::replace(&mut started, true) {
                    untrack(|| document.choose(id, key, name));
                }
            });
            let names: Vec<String> = names.iter().map(|n| capital(n)).collect();
            ComboBox::new(names, value).named(p.label).into()
        }
        // It has a line of its own, below this one.
        Holds::Color(_) => Paint::with(move |pen| {
            let r = pen.rect();
            let [red, green, blue] = document
                .model
                .with(|m| m.generator(id).map(|g| g.color(key)))
                .unwrap_or_default();
            let edge = pen.styles.palette.field_border;
            pen.frame(r, 3., Color::from_rgb8(red, green, blue), edge);
        }),
    };
    let mut line = Pins::layout()
        .height(sizes.row)
        .at(|r| r, named(p, sizes))
        .at(
            move |r| {
                let x = split(r, sizes) + 8.;
                Rect::from_xywh(x, r.center().y - 11., r.max.x - taken - x, 22.)
            },
            editor,
        );
    if varies {
        let value = signal(f64::from(g.variance(key)) * 100.);
        keep(document, id, key, move || {
            let v = value.get() as f32 / 100.;
            Box::new(move |s| s.variance = Some(v))
        });
        let field = NumberField::new(format!("Variance of {}", p.label), value, 0.0..=100.)
            .precision(0)
            .step(1.)
            .unit("%")
            .unlabelled();
        let tip = "How much parts differ from each other, by chance";
        line = line.at(
            move |r| {
                let x = r.max.x - 26. - 2. * BUTTON - VARIANCE - 1.;
                Rect::from_xywh(x, r.center().y - 11., VARIANCE, 22.)
            },
            astra::widgets::Tooltip::new(tip).with(field),
        );
    }
    let mut x = 26. + buttons;
    for (which, what) in curves.into_iter().flatten() {
        let from = x;
        x -= BUTTON;
        let changed = memo(move || {
            document.model.with(|m| {
                let s = m.generator(id).and_then(|g| g.settings.get(key));
                s.is_some_and(|s| match which {
                    Which::Across => s.across.is_some(),
                    Which::Along => s.along.is_some(),
                })
            })
        });
        let toggle = Press::new(
            format!("Curve of {} {what}", p.label),
            Size::new(BUTTON, 22.),
            move |pen, state| {
                let r = pen.rect();
                if state.on || state.hovered {
                    let t = pen.tones;
                    pen.fill(r, 3., if state.on { t.toggled } else { t.hover });
                }
                // The two kinds have the same colours everywhere.
                let color = match which {
                    Which::Across => Color::from_hex(0xA6E7A1),
                    Which::Along => Color::from_hex(0x8FC7FF),
                };
                let ink = if changed.get() || state.on {
                    color
                } else {
                    pen.dim()
                };
                pen.icon(icons::CURVE, r.center().x, r.center().y, 14., ink);
            },
            move |_| {
                open.update(|o| {
                    if !o.remove(&(key, which)) {
                        o.insert((key, which));
                    }
                });
            },
        )
        .on(memo(move || open.with(|o| o.contains(&(key, which)))));
        line = line.at(
            move |r| Rect::from_xywh(r.max.x - from, r.center().y - 11., BUTTON, 22.),
            toggle.tip(),
        );
    }
    let differs = memo(move || {
        document.model.with(|m| {
            m.generator(id)
                .is_some_and(|g| g.settings.contains_key(key))
        })
    });
    line.at(
        |r| Rect::from_xywh(r.max.x - 24., r.center().y - 10., 20., 20.),
        reset_button(p, differs, move || document.reset(id, key)),
    )
    .build()
}

/// The name of a property, at the left of its line. What it does is said for as long as the
/// pointer is over it.
pub fn named(p: &'static Property, sizes: Sizes) -> Element {
    let label = Paint::with(move |pen| {
        let r = pen.rect();
        let x = split(r, sizes);
        let (ink, rule) = (pen.ink(), pen.tones.rule);
        pen.fill(Rect::from_xywh(x, r.y(), 1., r.height()), 0., rule);
        let inset = if sizes.compact { 10. } else { 14. };
        let room = x - r.x() - inset - 6.;
        pen.fit(r.x() + inset, r.center().y, room, p.label, Face::Ui, ink);
    });
    astra::widgets::Tooltip::new(p.about).with(label)
}
/// A button that puts a default back, for as long as something `differs` from it.
pub fn reset_button(
    p: &Property,
    differs: Memo<bool>,
    mut action: impl FnMut() + 'static,
) -> Element {
    Press::new(
        format!("Reset {}", p.label),
        Size::new(20., 20.),
        move |pen, state| {
            if !state.disabled {
                let r = pen.rect();
                let ink = if state.hovered {
                    pen.bright()
                } else {
                    pen.dim()
                };
                pen.icon(icons::RESET, r.center().x, r.center().y, 16., ink);
            }
        },
        move |_| action(),
    )
    .disabled(memo(move || !differs.get()))
    .into()
}

/// Names of choices begin with a capital in the editor.
pub fn capital(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

/// An editor that takes the whole width.
pub fn block(editor: impl Into<Element>) -> Element {
    Flex::column()
        .cross_align(Align::Fill)
        .padding(Insets::symmetric(12., 4.))
        .with([editor.into()])
}

fn color(document: Document, g: &Generator, p: &'static Property) -> Element {
    let (id, key) = (g.id, p.key);
    let [r, g, b] = g.color(key);
    let value = signal(Color::from_rgb8(r, g, b));
    keep(document, id, key, move || {
        let [r, g, b, _] = value.get().to_rgba8();
        let text = format!("#{r:02x}{g:02x}{b:02x}");
        Box::new(move |s| s.value = Some(Value::Text(text)))
    });
    block(ColorPicker::new(p.label, value))
}

fn plot(document: Document, g: &Generator, p: &'static Property, which: Which) -> Option<Element> {
    let (id, key) = (g.id, p.key);
    let curve = match which {
        Which::Across if p.across => g.across(key).cloned().unwrap_or_else(|| Curve::flat(1.)),
        Which::Along if p.along.is_some() => g.along(key),
        _ => return None,
    };
    let points: Vec<Point> = (curve.points().iter())
        .map(|p| Point::new(p[0], p[1]))
        .collect();
    let value = signal(Plot::new(points)?.smooth(true));
    keep(document, id, key, move || {
        let points: Vec<[f32; 2]> = value.with(|c| c.points().iter().map(|p| [p.x, p.y]).collect());
        Box::new(move |s| {
            let curve = Curve::new(points);
            match which {
                Which::Across => s.across = curve,
                Which::Along => s.along = curve,
            }
        })
    });
    let label = match which {
        Which::Across => format!("{} over the parent", p.label),
        Which::Along => format!("{} from base to tip", p.label),
    };
    Some(block(CurveEditor::new(label, value)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_numbers_can_be_read() {
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1_234_567), "1\u{202f}234\u{202f}567");
    }
}
