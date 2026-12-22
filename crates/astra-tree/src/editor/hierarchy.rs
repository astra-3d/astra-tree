//! The generators as cards: what grows on what.
use super::design::{At, DOCK, Face, look};
use super::document::{Document, color, node_types};
use super::parts::{Paint, Pins};
use super::{Panels, close_button, icons, library, strip_button};
use astra::Rect;
use astra::nodegraph::GraphEditor;
use astra::reactive::{memo, signal};
use astra::ui::Element;
use tree_model::{GeneratorId, Kind};

pub fn panel(document: Document, panels: Panels) -> Element {
    Pins::layout()
        .at(
            |r| Rect::from_xywh(r.x(), r.y(), r.width(), DOCK),
            Paint::with(move |pen| {
                let r = pen.rect();
                pen.dock(r, "Hierarchy", icons::GRAPH, 128.);
                let count = document.model.with(|m| m.generators().len());
                let dim = pen.dim();
                let text = format!("{count} generators");
                let x = r.max.x - 66.;
                pen.text_at(At::End, x, r.center().y, &text, Face::Small, dim);
            }),
        )
        .at(
            |r| Rect::from_xywh(r.x() + 104., r.y() + 4., 20., 20.),
            close_button("Close the hierarchy", panels.graph_open),
        )
        .at(
            |r| Rect::from_xywh(r.max.x - 53., r.y() + 3., 22., 22.),
            strip_button("Show all generators", icons::EXPAND, move |_| {
                document.camera.set(None);
            }),
        )
        .at(
            |r| Rect::from_xywh(r.max.x - 27., r.y() + 3., 22., 22.),
            strip_button("Only the hierarchy", icons::FIT, move |_| {
                panels.viewport_open.update(|v| *v = !*v);
            }),
        )
        .at(
            |r| Rect::new(r.x(), r.y() + DOCK, r.max.x, r.max.y),
            canvas(document),
        )
        .build()
}

fn canvas(document: Document) -> Element {
    let editor = GraphEditor::new(
        document.graph,
        document.camera,
        document.selection,
        |_, _, _| {},
        move |edit| document.apply(edit),
    )
    .node_types(node_types())
    .custom_picker(move |cx, offers| {
        let at = cx.pointer().filter(|p| cx.rect().contains(*p));
        let at = at.unwrap_or(cx.rect().center());
        let anchor = Rect::from_xywh(at.x, at.y, 1., 1.);
        library::picker(cx, anchor, offers, move |edit| document.apply(edit));
    })
    .colors(|name| Some(color(name)))
    .icons(move |node| {
        let id = GeneratorId(node.id as u32);
        let hidden = document
            .model
            .with(|m| m.generator(id).is_some_and(|g| g.hidden));
        if hidden {
            return Some(icons::EYE_OFF);
        }
        let kind = Kind::ALL.into_iter().find(|k| k.name() == node.category)?;
        Some(look(kind).icon)
    })
    .straight_links(signal(false))
    .view(document.view)
    .history(
        memo(move || document.can_undo()),
        memo(move || document.can_redo()),
    );
    Element::new(editor).clip(true)
}
