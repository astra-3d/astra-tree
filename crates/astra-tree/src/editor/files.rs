//! Opening, saving and exporting, with the questions they ask.
use super::document::{Document, write};
use super::grower::{Job, once};
use astra::reactive::untrack;
use astra::ui::EventCx;
use astra::widgets::Dialog;
use astra::{FileDialogMode, FileDialogRequest};
use std::path::Path;
use tree_export::{glb, obj};
use tree_mesh::{Mesh, Quality, mesh};
use tree_model::{GeneratorId, Model};

/// What to write.
#[derive(Clone, Copy, PartialEq)]
pub enum Export {
    /// One file with a mesh for every distance.
    Levels,
    Gltf,
    Obj,
}

fn request(mode: FileDialogMode, title: &str, kind: &str, extension: &str) -> FileDialogRequest {
    FileDialogRequest {
        title: title.into(),
        mode,
        filters: vec![(kind.into(), vec![extension.into()])],
        ..Default::default()
    }
}

pub fn open(cx: &mut EventCx<'_>, document: Document) {
    let ask = request(FileDialogMode::Open, "Open a model", "Astra Tree", "astree");
    if let Some(path) = cx.pick_path(&ask)
        && let Err(e) = document.open(&path)
    {
        Dialog::error(cx, &e);
    }
}
/// Asks for the mesh of a generator.
pub fn import(cx: &mut EventCx<'_>, document: Document, id: GeneratorId) {
    let ask = request(
        FileDialogMode::Open,
        "Choose a mesh",
        "Wavefront OBJ",
        "obj",
    );
    if let Some(path) = cx.pick_path(&ask)
        && let Err(e) = document.import(id, &path)
    {
        Dialog::error(cx, &e);
    }
}
/// Asks for the picture of a generator.
pub fn picture(cx: &mut EventCx<'_>, document: Document, id: GeneratorId) {
    let mut ask = request(FileDialogMode::Open, "Choose a picture", "Pictures", "png");
    ask.filters[0].1.extend(["jpg".into(), "jpeg".into()]);
    if let Some(path) = cx.pick_path(&ask)
        && let Err(e) = document.picture(id, &path)
    {
        Dialog::error(cx, &e);
    }
}
pub fn save(cx: &mut EventCx<'_>, document: Document) {
    match document.file() {
        Some(path) => save_to(cx, document, &path),
        None => save_as(cx, document),
    }
}
pub fn save_as(cx: &mut EventCx<'_>, document: Document) {
    let ask = request(
        FileDialogMode::Save,
        "Save the model",
        "Astra Tree",
        "astree",
    );
    if let Some(path) = cx.pick_path(&ask) {
        save_to(cx, document, &path);
    }
}
fn save_to(cx: &mut EventCx<'_>, document: Document, path: &Path) {
    if let Err(e) = document.save(path) {
        Dialog::error(cx, &e);
    }
}

pub fn export(cx: &mut EventCx<'_>, document: Document, what: Export) {
    let (kind, extension) = match what {
        Export::Obj => ("Wavefront OBJ", "obj"),
        _ => ("glTF", "glb"),
    };
    let ask = request(FileDialogMode::Save, "Export the plant", kind, extension);
    let Some(path) = cx.pick_path(&ask) else {
        return;
    };
    let (model, quality) = untrack(|| (document.model.get(), document.quality()));
    match export_to(&model, quality, what, &path) {
        Ok(text) => document.note.set(Some((false, text))),
        Err(e) => Dialog::error(cx, &e),
    }
}

/// Grows a model and writes it. Returns what was written, for people.
pub fn export_to(
    model: &Model,
    quality: Quality,
    what: Export,
    path: &Path,
) -> Result<String, String> {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let name = if model.name.is_empty() {
        &*stem
    } else {
        &model.name
    };
    let nothing = || "There is nothing to export: no generator makes any parts.".to_string();
    let done = |meshes: &[&Mesh]| {
        let counts: Vec<String> = meshes.iter().map(|m| m.triangles().to_string()).collect();
        format!("Wrote {}: {} triangles", path.display(), counts.join(", "))
    };
    if what == Export::Levels {
        let plant = tree_grow::grow(model, tree_grow::Limits::default());
        let levels = Quality::LEVELS.map(|q| mesh(model, &plant, q));
        let file = glb(&levels.each_ref(), name).ok_or_else(nothing)?;
        write(path, &file)?;
        return Ok(done(&levels.each_ref()));
    }
    let grown = once(&Job {
        model: model.clone(),
        quality,
    });
    if grown.mesh.indices.is_empty() {
        return Err(nothing());
    }
    if what == Export::Gltf {
        write(path, &glb(&[&grown.mesh], name).ok_or_else(nothing)?)?;
    } else {
        for (file, bytes) in obj(&grown.mesh, name, &stem) {
            write(&path.with_file_name(file), &bytes)?;
        }
    }
    Ok(done(&[&grown.mesh]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_model::examples::EXAMPLES;

    #[test]
    fn exports_are_whole_files() {
        let folder = std::env::temp_dir().join(format!("astra-tree-export-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let model = (EXAMPLES[3].model)();
        for (what, file) in [
            (Export::Levels, "all.glb"),
            (Export::Gltf, "one.glb"),
            (Export::Obj, "one.obj"),
        ] {
            let text = export_to(&model, Quality::Low, what, &folder.join(file)).unwrap();
            assert!(text.contains(file), "{text}");
        }
        let mut names: Vec<_> = std::fs::read_dir(&folder)
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        // The twigs of a shrub are cards at this quality, so there is a picture too.
        // Its stems have bark from a photo.
        let expected = [
            "all.glb",
            "one.glb",
            "one.mtl",
            "one.obj",
            "one_cards.png",
            "one_smooth.png",
            "one_smooth_normal.jpg",
        ];
        assert_eq!(names, expected);
        let empty = Model::new("Empty");
        assert!(export_to(&empty, Quality::Low, Export::Gltf, &folder.join("no.glb")).is_err());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
