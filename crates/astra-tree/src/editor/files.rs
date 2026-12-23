//! Opening, saving and exporting, with the questions they ask.
use super::document::{Document, write};
use super::grower::{Job, once};
use astra::reactive::untrack;
use astra::ui::EventCx;
use astra::widgets::Dialog;
use astra::{FileDialogMode, FileDialogRequest};
use std::path::{Path, PathBuf};
use tree_export::{Engine, glb, obj};
use tree_mesh::{Mesh, Quality, mesh};
use tree_model::{GeneratorId, Model};

/// What to write.
#[derive(Clone, Copy, PartialEq)]
pub enum Export {
    /// One file with a mesh for every distance.
    Levels,
    /// The same with all that an engine needs, in one of its projects.
    For(Engine),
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
        Export::For(engine) => (engine.name(), engine.ending()),
        _ => ("glTF", "glb"),
    };
    let title = match what {
        Export::For(Engine::Godot) => "Export into a Godot project",
        Export::For(Engine::Unity) => "Export into the Assets of a Unity project",
        _ => "Export the plant",
    };
    let ask = request(FileDialogMode::Save, title, kind, extension);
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
    let project = match what {
        Export::For(engine) => project_of(engine, path)?,
        _ => None,
    };
    if matches!(what, Export::Levels | Export::For(_)) {
        let plant = tree_grow::grow(model, tree_grow::Limits::default());
        let levels = Quality::LEVELS.map(|q| mesh(model, &plant, q));
        let file = glb(&levels.each_ref(), name).ok_or_else(nothing)?;
        let mut text = done(&levels.each_ref());
        if let Export::For(engine) = what {
            // The shaders first, or the engine imports the plant without them.
            text += &equip(engine, project.as_deref(), path)?;
        }
        write(path, &file)?;
        return Ok(text);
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

/// The project of an engine that a file is in.
fn project_of(engine: Engine, path: &Path) -> Result<Option<PathBuf>, String> {
    let path = std::path::absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let found = |is: &dyn Fn(&Path) -> bool| path.ancestors().skip(1).find(|p| is(p));
    let (project, wanted) = match engine {
        Engine::Godot => (
            found(&|p| p.join("project.godot").is_file()),
            "This folder is in no Godot project. Choose one beside or below a project.godot.",
        ),
        Engine::Unity => {
            let project = found(&|p| p.join("ProjectSettings").is_dir());
            let inside = project.filter(|p| path.starts_with(p.join("Assets")));
            (
                inside,
                "This folder is not in the Assets of a Unity project. Choose one there.",
            )
        }
        Engine::Unreal => return Ok(None),
    };
    match project {
        Some(p) => Ok(Some(p.to_path_buf())),
        None => Err(wanted.into()),
    }
}
/// Puts what an engine needs besides the plant into its project. Files that somebody changed
/// stay as they are. Returns what people should know.
fn equip(engine: Engine, project: Option<&Path>, path: &Path) -> Result<String, String> {
    let make = |folder: &Path| {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))
    };
    let mut kept = 0;
    if let Some(project) = project {
        let folder = project.join(engine.folder());
        // What we wrote the last time, to know which files are still ours.
        let list = folder.join(if engine == Engine::Unity {
            "written~"
        } else {
            ".written"
        });
        let before = std::fs::read_to_string(&list).unwrap_or_default();
        let mut now = String::new();
        for (name, text) in engine.kit() {
            let file = folder.join(name);
            let line = |bytes: &[u8]| format!("{:016x} {name}\n", print(bytes));
            let there = std::fs::read(&file).ok();
            let changed = there
                .as_ref()
                .is_some_and(|b| b != text.as_bytes() && !before.contains(&line(b)));
            if changed {
                kept += 1;
                continue;
            }
            now += &line(text.as_bytes());
            if there.is_none_or(|b| b != text.as_bytes()) {
                make(file.parent().unwrap_or(&folder))?;
                write(&file, text.as_bytes())?;
            }
        }
        if now != before {
            write(&list, now.as_bytes())?;
        }
    }
    let plant = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    if let Some((end, text)) = engine.beside(&plant.to_string_lossy()) {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let file = path.with_file_name(format!("{stem}{end}"));
        if engine == Engine::Unreal || !file.exists() {
            write(&file, text.as_bytes())?;
        }
    }
    Ok(match (engine, kept) {
        (Engine::Unreal, _) => {
            ". In Unreal: Tools > Execute Python Script, and choose the file _import.py".into()
        }
        (_, 0) => format!(". {} sets it up by itself", engine.name()),
        (_, n) => format!(
            ". {n} files in {} were changed and are kept",
            engine.folder()
        ),
    })
}
/// A number for the content of a file (FNV-1a).
fn print(bytes: &[u8]) -> u64 {
    let step = |h: u64, b: &u8| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, step)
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

    #[test]
    fn engines_get_all_they_need() {
        let folder =
            std::env::temp_dir().join(format!("astra-tree-engines-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        for sub in [
            "godot/plants",
            "unity/Assets/Plants",
            "unity/ProjectSettings",
        ] {
            std::fs::create_dir_all(folder.join(sub)).unwrap();
        }
        std::fs::write(folder.join("godot/project.godot"), "").unwrap();
        let model = (EXAMPLES[3].model)();
        let export = |engine, file: &str| {
            export_to(
                &model,
                Quality::Low,
                Export::For(engine),
                &folder.join(file),
            )
        };
        // Outside of a project nothing is written.
        assert!(export(Engine::Godot, "a.glb").is_err());
        assert!(export(Engine::Unity, "unity/a.astraplant").is_err());
        assert!(!folder.join("a.glb").exists());

        export(Engine::Godot, "godot/plants/a.glb").unwrap();
        export(Engine::Unity, "unity/Assets/Plants/a.astraplant").unwrap();
        for (engine, project) in [(Engine::Godot, "godot"), (Engine::Unity, "unity")] {
            for (name, text) in engine.kit() {
                let file = folder.join(project).join(engine.folder()).join(name);
                assert_eq!(std::fs::read_to_string(file).unwrap(), *text);
            }
        }
        let settings = folder.join("godot/plants/a.glb.import");
        assert!(settings.is_file());

        // What people changed stays, and an older file of ours does not.
        let kit = folder.join("godot").join(Engine::Godot.folder());
        std::fs::write(&settings, "mine").unwrap();
        std::fs::write(kit.join("bark.gdshader"), "mine").unwrap();
        std::fs::write(kit.join("setup.gd"), "old").unwrap();
        let list = std::fs::read_to_string(kit.join(".written")).unwrap();
        std::fs::write(
            kit.join(".written"),
            format!("{list}{:016x} setup.gd\n", print(b"old")),
        )
        .unwrap();
        let text = export(Engine::Godot, "godot/plants/a.glb").unwrap();
        assert!(text.contains("1 files"), "{text}");
        let read = |file: &Path| std::fs::read_to_string(file).unwrap();
        assert_eq!(read(&settings), "mine");
        assert_eq!(read(&kit.join("bark.gdshader")), "mine");
        assert!(read(&kit.join("setup.gd")).contains("static func dress"));

        export(Engine::Unreal, "a b.glb").unwrap();
        let script = read(&folder.join("a b_import.py"));
        assert!(script.contains("a b.glb\"\n") && !script.contains("@PLANT@"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
