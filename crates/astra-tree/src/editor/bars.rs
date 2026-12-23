//! The title bar with the menus, the toolbar and the status bar.
use super::design::{At, Face, ROOMY};
use super::details::grouped;
use super::document::Document;
use super::files::{self, Export};
use super::parts::{Look, Paint, Pins, Press, button};
use super::{Panels, icons};
use astra::nodegraph::Edit;
use astra::reactive::{Signal, memo, untrack};
use astra::ui::{Element, EventCx};
use astra::widgets::{Dropdown, Icon, Menu, MenuEntry, TitleBar};
use astra::{Rect, Size};
use tree_export::Engine;
use tree_mesh::Quality;
use tree_model::examples::{EXAMPLES, Group};

/// `Ctrl` or `⌘` with a key, as the platform writes it.
fn keys(key: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("⌘{key}")
    } else {
        format!("Ctrl {key}")
    }
}
fn item(
    title: &str,
    icon: impl Into<Option<Icon>>,
    action: impl FnMut(&mut EventCx<'_>) + 'static,
) -> MenuEntry {
    MenuEntry::item(title, icon, action)
}

pub fn title_bar(document: Document, panels: Panels) -> Element {
    let menus: [(&str, f32, f32, Menu); 4] = [
        (
            "File",
            140.,
            40.,
            Menu::dropdown("File", move || file_menu(document)),
        ),
        (
            "Edit",
            184.,
            42.,
            Menu::dropdown("Edit", move || edit_menu(document)),
        ),
        (
            "Examples",
            230.,
            76.,
            Menu::dropdown("Examples", move || example_menu(document)),
        ),
        (
            "View",
            310.,
            44.,
            Menu::dropdown("View", move || view_menu(panels)),
        ),
    ];
    // The bar starts after its padding, or after the buttons of the system.
    let mut row = Pins::layout().height(28.).at(
        |r| r,
        Paint::with(|pen| {
            let r = pen.rect();
            let (x, y) = (r.x() - PADDING, r.center().y);
            pen.logo(x + 10., y - 10.);
            let bright = pen.bright();
            pen.text(x + 44., y, "Astra Tree", Face::Brand, bright);
            pen.separator(x + 122., y, 14.);
        }),
    );
    for (name, x, width, menu) in menus {
        let press = Press::new(
            name,
            Size::new(width, 24.),
            move |pen, state| {
                let r = pen.rect();
                if state.hovered || state.pressed {
                    let hover = pen.tones.hover;
                    pen.fill(r, 3., hover);
                }
                let ink = if state.hovered {
                    pen.bright()
                } else {
                    pen.ink()
                };
                pen.text(r.x() + 8., r.center().y, name, Face::Menu, ink);
            },
            move |cx| {
                let r = cx.rect();
                menu.open(cx, r);
            },
        );
        row = row.at(
            move |r| {
                let x = r.x() - PADDING + x - 8.;
                Rect::from_xywh(x, r.center().y - 12., width, 24.)
            },
            press,
        );
    }
    TitleBar::new().with([row.build()])
}
/// What the title bar keeps free at its sides, which the design counts from the window.
const PADDING: f32 = 8.;

/// The name of the model in the middle of the title bar.
pub fn model_name(document: Document) -> Element {
    Paint::with(move |pen| {
        let r = pen.rect();
        let (x, y) = (r.center().x, r.center().y);
        let (dim, ink) = (pen.dim(), pen.ink());
        let width = pen.text_at(At::Middle, x + 8., y, &document.title(), Face::Button, ink);
        pen.icon(icons::FOLDER, x - width / 2. - 8., y, 16., dim);
    })
}

fn file_menu(document: Document) -> Dropdown {
    let mut entries = vec![
        item("New", icons::NEW, move |_| document.clear()).shortcut(keys("N")),
        item("Open…", icons::OPEN, move |cx| files::open(cx, document)).shortcut(keys("O")),
        item("Save", icons::SAVE, move |cx| files::save(cx, document)).shortcut(keys("S")),
        item("Save as…", icons::SAVE, move |cx| {
            files::save_as(cx, document)
        })
        .shortcut(keys("⇧S")),
        MenuEntry::separator(),
    ];
    entries.extend(exports(document));
    Dropdown::new(entries)
}
fn exports(document: Document) -> Vec<MenuEntry> {
    let export = move |name: &str, what: Export| {
        item(name, icons::EXPORT, move |cx| {
            files::export(cx, document, what)
        })
    };
    vec![
        export("Export for Godot…", Export::For(Engine::Godot)),
        export("Export for Unity…", Export::For(Engine::Unity)),
        export("Export for Unreal (untested)…", Export::For(Engine::Unreal)),
        MenuEntry::separator(),
        export("Export glTF, all levels…", Export::Levels),
        export("Export glTF, this quality…", Export::Gltf),
        export("Export OBJ, this quality…", Export::Obj),
    ]
}
fn edit_menu(document: Document) -> Dropdown {
    let (undo, redo) = untrack(|| (document.can_undo(), document.can_redo()));
    let selected = move || match document.open.get_untracked() {
        Some(_) => document.picked.get_untracked(),
        None => document.selection.get_untracked(),
    };
    // The same commands are for generators and for nodes, whichever are shown.
    let edit = move |edit| match document.open.get_untracked() {
        Some(_) => document.weave(edit),
        None => document.apply(edit),
    };
    let nothing = selected().is_empty();
    Dropdown::new(vec![
        item("Undo", icons::UNDO, move |_| document.apply(Edit::Undo))
            .shortcut(keys("Z"))
            .disabled(!undo),
        item("Redo", icons::REDO, move |_| document.apply(Edit::Redo))
            .shortcut(keys("⇧Z"))
            .disabled(!redo),
        MenuEntry::separator(),
        item("Another plant of this kind", icons::DICE, move |_| {
            document.reseed(None);
        }),
        item("Duplicate", icons::BACKUP, move |_| {
            edit(Edit::Duplicate(selected()));
        })
        .disabled(nothing),
        item("Delete", icons::TRASH, move |_| {
            edit(Edit::Delete(selected()));
        })
        .shortcut("Del")
        .disabled(nothing),
    ])
}
fn example_menu(document: Document) -> Dropdown {
    let entries = Group::ALL.into_iter().map(|group| {
        let examples = EXAMPLES.iter().filter(|e| e.group == group).map(|e| {
            item(e.name, icons::GROUND, move |_| {
                document.replace((e.model)(), None);
            })
        });
        MenuEntry::submenu(group.name(), icons::GROUND, examples.collect())
    });
    Dropdown::new(entries.collect())
}
fn view_menu(panels: Panels) -> Dropdown {
    let toggle = |name: &str, icon: Icon, on: Signal<bool>| {
        item(name, icon, move |_| on.update(|v| *v = !*v)).selected(on.get_untracked())
    };
    Dropdown::new(vec![
        toggle("Library", icons::LIBRARY, panels.library_open),
        toggle("Viewport", icons::CUBE, panels.viewport_open),
        toggle("Hierarchy", icons::GRAPH, panels.graph_open),
        toggle("Details", icons::DETAILS, panels.details_open),
    ])
}

/// Width of the button for one quality.
const PLACE: f32 = 70.;

/// Where the tools are, from the left edge: five plain ones, the main one and the export
/// button, with the separators between them.
fn tool_spots(width: f32) -> ([(f32, f32); 7], [f32; 2]) {
    let small = width < ROOMY;
    let mut x = 8.;
    let mut spots = [(0., 0.); 7];
    let mut lines = [0.; 2];
    for (i, spot) in spots.iter_mut().enumerate() {
        let wide = [70., 76., 72., 72., 72., 134., 104.][i];
        if i == 3 {
            lines[0] = x;
            x += 8.;
        } else if i == 5 {
            lines[1] = x;
            x += 16.;
        }
        let w = if small && i < 5 { 36. } else { wide };
        *spot = (x, w);
        x += w + if i == 5 { 8. } else { 0. };
    }
    (spots, lines)
}

pub fn toolbar(document: Document) -> Element {
    let all = Quality::ALL.len() as f32 * PLACE;
    let mut bar = Pins::layout().at(
        |r| r,
        Paint::with(move |pen| {
            let r = pen.rect();
            let y = r.center().y;
            for x in tool_spots(r.width()).1 {
                pen.separator(r.x() + x, y, 24.);
            }
            let x = r.max.x - all - 16.;
            let (dim, ink) = (pen.dim(), pen.ink());
            if r.width() > 980. {
                pen.icon(icons::LAYERS, x - 72., y, 16., dim);
                pen.text(x - 57., y, "Quality", Face::Button, ink);
            }
            let (field, edge) = (pen.tones.recess, pen.styles.palette.field_border);
            pen.frame(Rect::from_xywh(x, y - 13., all + 4., 26.), 3., field, edge);
        }),
    );
    let size = Size::new(36., 28.);
    type Act = Box<dyn FnMut(&mut EventCx<'_>)>;
    let tool =
        |name, icon, text, action: Act| button(name, icon, text, false, Look::Bare, size, action);
    let tools = [
        tool(
            "New",
            icons::NEW,
            "New",
            Box::new(move |_| document.clear()),
        ),
        tool(
            "Open a model",
            icons::OPEN,
            "Open",
            Box::new(move |cx| files::open(cx, document)),
        ),
        tool(
            "Save the model",
            icons::SAVE,
            "Save",
            Box::new(move |cx| files::save(cx, document)),
        ),
        tool(
            "Undo",
            icons::UNDO,
            "Undo",
            Box::new(move |_| document.apply(Edit::Undo)),
        )
        .disabled(memo(move || !document.can_undo())),
        tool(
            "Redo",
            icons::REDO,
            "Redo",
            Box::new(move |_| document.apply(Edit::Redo)),
        )
        .disabled(memo(move || !document.can_redo())),
        button(
            "Another plant of this kind",
            icons::DICE,
            "Another plant",
            false,
            Look::Main,
            size,
            move |_| document.reseed(None),
        ),
        button(
            "Export",
            icons::EXPORT,
            "Export",
            true,
            Look::Plain,
            size,
            move |cx| {
                let r = cx.rect();
                Dropdown::new(exports(document)).open_at(cx, r);
            },
        ),
    ];
    for (i, tool) in tools.into_iter().enumerate() {
        bar = bar.at(
            move |r| {
                let (x, w) = tool_spots(r.width()).0[i];
                Rect::from_xywh(r.x() + x, r.center().y - 14., w, 28.)
            },
            tool.tip(),
        );
    }
    for (i, quality) in Quality::ALL.into_iter().enumerate() {
        let name = quality.name();
        let press = Press::new(
            format!("Quality {name}"),
            Size::new(PLACE, 22.),
            move |pen, state| {
                let r = pen.rect();
                let t = pen.tones;
                let fill = match (state.on, state.hovered) {
                    (true, _) => Some(t.primary),
                    (_, true) => Some(t.hover),
                    _ => None,
                };
                if let Some(fill) = fill {
                    pen.fill(r, 3., fill);
                }
                let ink = if state.on { pen.bright() } else { pen.ink() };
                pen.text_at(
                    At::Middle,
                    r.center().x,
                    r.center().y,
                    name,
                    Face::Button,
                    ink,
                );
            },
            move |_| document.quality.set_if_changed(i),
        )
        .on(memo(move || document.quality.get() == i));
        bar = bar.at(
            move |r| {
                let x = r.max.x - all - 14. + i as f32 * PLACE;
                Rect::from_xywh(x, r.center().y - 11., PLACE, 22.)
            },
            press,
        );
    }
    bar.build()
}

pub fn status_bar(document: Document) -> Element {
    Paint::with(move |pen| {
        let r = pen.rect();
        let y = r.center().y;
        let (ink, t) = (pen.ink(), pen.tones);
        let (panel, window) = {
            let a = &pen.styles.palette.anchors;
            (a.surface, a.background)
        };
        pen.fill(r, 0., panel);
        let note = document.note.get();
        let grown = document.grown.get();
        let x = r.x() + 16.;
        let cut = grown.as_ref().is_some_and(|g| g.cut || g.mesh.cut);
        let text = match (&note, &grown) {
            (Some((_, text)), _) => text.clone(),
            _ if document.busy.get() => "Growing…".into(),
            _ if cut => "Parts are missing: this would be too large to handle.".into(),
            (_, Some(g)) => format!("Grown in {} ms", g.took.as_millis()),
            _ => String::new(),
        };
        if note.as_ref().is_some_and(|n| n.0) || cut {
            pen.dot(x, y, 6., t.error);
            pen.icon(icons::CLOSE, x, y, 9., window);
        } else if document.busy.get() {
            pen.icon(icons::COMPUTE, x, y, 14., t.accent_text);
        } else {
            pen.dot(x, y, 6., t.positive);
            pen.icon(icons::CHECK, x, y, 12., window);
        }
        let Some(g) = grown else {
            pen.fit(x + 16., y, r.width() - 40., &text, Face::Small, ink);
            return;
        };
        let parts: usize = g.counts.iter().sum();
        let height = g.mesh.bounds[1][1] - g.mesh.bounds[0][1].min(0.);
        let facts = [
            format!("{} parts", grouped(parts)),
            format!("{} triangles", grouped(g.mesh.triangles())),
            format!("{height:.1} m high"),
        ];
        let mut end = r.max.x - 16.;
        for (i, fact) in facts.iter().enumerate().rev() {
            end -= pen.text_at(At::End, end, y, fact, Face::Small, ink) + 14.;
            if i > 0 {
                pen.separator(end, y, 12.);
                end -= 14.;
            }
        }
        pen.fit(x + 16., y, end - x - 30., &text, Face::Small, ink);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_do_not_run_into_the_qualities() {
        for width in [1000., 1280., ROOMY, 1920.] {
            let (x, w) = tool_spots(width).0[6];
            let free = width - Quality::ALL.len() as f32 * PLACE - 16. - 80.;
            assert!(x + w < free, "{width}");
        }
    }
}
