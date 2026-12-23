//! The open model with its history, and what the hierarchy shows of it.
use super::design::look;
use super::grower::{Grown, Job};
use astra::canvas::{Camera, Selection};
use astra::nodegraph::{Edit, Graph, Link, Node, Port, Socket};
use astra::reactive::{Signal, batch, signal, untrack};
use astra::style::{GraphStyle, SplitCards, Styles, Theme};
use astra::{Point, Rect, Size};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tree_mesh::Quality;
use tree_model::material::{Material, MaterialId, NodeId};
use tree_model::presets::PRESETS;
use tree_model::{Form, GeneratorId, Kind, MAX_PICTURES, Model, ModelError, Picture};

/// Changes of one setting that follow each other this quickly are one step to undo.
const GESTURE: Duration = Duration::from_millis(700);
/// Steps that can be undone. A model takes a few kilobytes.
const STEPS: usize = 300;
/// Room for a model with as many pictures and meshes as anyone needs.
const LARGEST_FILE: u64 = 256 << 20;

/// The model at one time, and the file it belongs to.
#[derive(Clone)]
struct Revision {
    model: Rc<Model>,
    file: Option<PathBuf>,
}

/// Whose setting it is.
#[derive(Clone, Copy, PartialEq)]
pub enum Owner {
    Generator(GeneratorId),
    Node(MaterialId, NodeId),
}

#[derive(Default)]
struct History {
    past: Vec<Revision>,
    future: Vec<Revision>,
    /// The setting that was changed last, and when.
    last: Option<(Owner, &'static str, Instant)>,
}

/// Everything about the open model. Cheap to copy, as it holds only signals.
#[derive(Clone, Copy)]
pub struct Document {
    pub model: Signal<Rc<Model>>,
    /// The model as cards.
    pub graph: Signal<Rc<Graph>>,
    pub camera: Signal<Option<Camera>>,
    pub view: Signal<Option<(Rect, Camera)>>,
    pub selection: Signal<Selection>,
    /// The material that is shown in place of the hierarchy, its nodes as cards, and which of
    /// them are selected.
    pub open: Signal<Option<MaterialId>>,
    pub nodes: Signal<Rc<Graph>>,
    pub node_camera: Signal<Option<Camera>>,
    pub node_view: Signal<Option<(Rect, Camera)>>,
    pub picked: Signal<Selection>,
    /// What the nodes make, and the cards that are folded, which show nothing of it.
    pub pictures: Signal<super::materials::Pictures>,
    pub folded: Signal<BTreeSet<(MaterialId, u64)>>,
    history: Signal<History>,
    file: Signal<Option<PathBuf>>,
    saved: Signal<Rc<Model>>,
    /// Goes up when settings change somewhere else than in their own controls.
    pub round: Signal<u64>,
    /// The place in [`Quality::ALL`].
    pub quality: Signal<usize>,
    /// The newest plant.
    pub grown: Signal<Option<Arc<Grown>>>,
    pub busy: Signal<bool>,
    /// The last thing worth telling, until something else happens. True for trouble.
    pub note: Signal<Option<(bool, String)>>,
}

impl Document {
    #[cfg(test)]
    pub fn new(model: Model) -> Self {
        Self::with_file(model, None)
    }
    pub fn with_file(model: Model, file: Option<PathBuf>) -> Self {
        let model = Rc::new(model);
        let first = model.generators().get(1).map(|g| u64::from(g.id.0));
        Self {
            graph: signal(Rc::new(cards(&model))),
            camera: signal(None),
            view: signal(None),
            selection: signal(first.into_iter().collect()),
            open: signal(None),
            nodes: signal(Rc::new(super::materials::cards(
                &model,
                None,
                &BTreeSet::new(),
            ))),
            node_camera: signal(None),
            node_view: signal(None),
            picked: signal(Selection::new()),
            pictures: signal(Rc::default()),
            folded: signal(BTreeSet::new()),
            history: signal(History::default()),
            file: signal(file),
            saved: signal(model.clone()),
            model: signal(model),
            round: signal(0),
            quality: signal(3),
            grown: signal(None),
            busy: signal(false),
            note: signal(None),
        }
    }

    pub fn quality(self) -> Quality {
        Quality::ALL[self.quality.get().min(Quality::ALL.len() - 1)]
    }
    /// The one generator that is selected.
    pub fn selected(self) -> Option<GeneratorId> {
        self.selection.with(|s| match (s.first(), s.len()) {
            (Some(&id), 1) => Some(GeneratorId(id as u32)),
            _ => None,
        })
    }
    /// Everything that changes how the plant looks. Names and places of cards do not.
    pub fn job(self) -> Job {
        let mut model = self.model.with(|m| (**m).clone());
        let ids: Vec<_> = model.generators().iter().map(|g| g.id).collect();
        for id in ids {
            if let Some(g) = model.generator_mut(id) {
                g.at = [0.; 2];
                g.name.clear();
            }
        }
        let materials = model.materials().iter().map(Material::id);
        for id in materials.collect::<Vec<_>>() {
            if !model.generators().iter().any(|g| g.material == Some(id)) {
                model.remove_material(id);
            } else if let Some(m) = model.material_mut(id) {
                *m = m.painted();
            }
        }
        model.name.clear();
        Job {
            model,
            quality: self.quality(),
        }
    }
    pub fn select(self, id: GeneratorId) {
        let only = Selection::from([u64::from(id.0)]);
        self.show_material(None);
        self.selection.set_if_changed(only);
    }
    /// The name for the title bar, with a mark if there is something to save.
    pub fn title(self) -> String {
        let name = self.file.with(|f| {
            let name = f.as_ref()?.file_stem()?;
            Some(name.to_string_lossy().into_owned())
        });
        let name = name.unwrap_or_else(|| self.model.with(|m| m.name.clone()));
        let mark = if self.is_changed() { " •" } else { "" };
        format!("{name}{mark}")
    }
    pub fn is_changed(self) -> bool {
        self.model.with(|m| self.saved.with(|s| m != s))
    }

    fn now(self) -> Revision {
        Revision {
            model: self.model.get_untracked(),
            file: self.file.get_untracked(),
        }
    }
    fn show(self, to: Revision) {
        batch(|| {
            self.graph.set(Rc::new(cards(&to.model)));
            self.selection.update(|s| {
                s.retain(|&id| to.model.generator(GeneratorId(id as u32)).is_some());
            });
            let open = self.open.get_untracked();
            let open = open.filter(|id| to.model.material(*id).is_some());
            self.open.set_if_changed(open);
            let folded = self.folded.get_untracked();
            let nodes = super::materials::cards(&to.model, open, &folded);
            self.picked
                .update(|s| s.retain(|&id| nodes.node(id).is_some()));
            self.nodes.set(Rc::new(nodes));
            self.model.set(to.model);
            self.file.set(to.file);
            self.round.update(|r| *r += 1);
            self.note.set_if_changed(None);
        });
    }
    /// Changes the model as one step to undo. Nothing happens if `change` fails or leaves it
    /// as it was.
    pub fn step(self, change: impl FnOnce(&mut Model) -> Result<(), ModelError>) {
        let before = self.now();
        let mut model = (*before.model).clone();
        if let Err(e) = change(&mut model) {
            self.note.set(Some((true, e.to_string())));
            return;
        }
        if model == *before.model {
            return;
        }
        let file = before.file.clone();
        self.remember(before);
        self.show(Revision {
            model: Rc::new(model),
            file,
        });
    }
    fn remember(self, before: Revision) {
        self.history.update(|h| {
            if h.past.len() == STEPS {
                h.past.remove(0);
            }
            h.past.push(before);
            h.future.clear();
            h.last = None;
        });
    }
    /// Changes one setting. Its own control asks for it, so that is not built again.
    pub fn set(
        self,
        id: GeneratorId,
        key: &'static str,
        change: impl FnOnce(&mut tree_model::Setting),
    ) {
        self.adjust(Owner::Generator(id), key, |m| {
            if let Some(g) = m.generator_mut(id) {
                g.change(key, change);
            }
        });
    }
    /// Changes one setting of anything. Many changes in a row are one step to undo.
    pub fn adjust(self, owner: Owner, key: &'static str, change: impl FnOnce(&mut Model)) {
        let before = self.now();
        let mut model = (*before.model).clone();
        change(&mut model);
        if model == *before.model {
            return;
        }
        let now = Instant::now();
        let same = untrack(|| {
            self.history.with(|h| {
                h.last
                    .is_some_and(|(i, k, at)| (i, k) == (owner, key) && now - at < GESTURE)
            })
        });
        if !same {
            self.remember(before);
        }
        self.history.update(|h| h.last = Some((owner, key, now)));
        batch(|| {
            self.model.set(Rc::new(model));
            self.note.set_if_changed(None);
        });
    }
    /// Puts the default back.
    pub fn reset(self, id: GeneratorId, key: &'static str) {
        self.step(|m| {
            if let Some(g) = m.generator_mut(id) {
                g.settings.remove(key);
            }
            Ok(())
        });
    }
    /// Makes a choice, on which it depends what else there is to set.
    pub fn choose(self, id: GeneratorId, key: &'static str, name: &'static str) {
        self.step(|m| {
            if let Some(g) = m.generator_mut(id) {
                g.set_choice(key, name);
            }
            Ok(())
        });
    }
    /// Lets a reference repeat another generator, or nothing.
    pub fn refer(self, id: GeneratorId, to: Option<GeneratorId>) {
        self.step(|m| m.refer(id, to));
    }
    /// Gives a generator a mesh from an OBJ file. The model keeps a copy of it.
    pub fn import(self, id: GeneratorId, path: &Path) -> Result<(), String> {
        let text = text(path)?;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let form = Form::from_obj(&name, &text);
        let form = form.map_err(|e| format!("{}: {e}", path.display()))?;
        self.step(|m| {
            if let Some(g) = m.generator_mut(id) {
                g.form = Some(form.into());
            }
            Ok(())
        });
        Ok(())
    }
    /// Gives a generator a picture for its bark or leaves. The model keeps a copy of it.
    pub fn picture(self, id: GeneratorId, path: &Path) -> Result<(), String> {
        let model = self.model.get_untracked();
        let leaf = model.generator(id).and_then(|g| g.takes_picture());
        let Some(leaf) = leaf else {
            return Ok(());
        };
        if model.pictures().len() >= MAX_PICTURES {
            return Err(format!(
                "{MAX_PICTURES} different pictures are the most for a model"
            ));
        }
        let file = bytes(path)?;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let picture = Picture::read(&name, leaf, &file);
        let picture = picture.map_err(|e| format!("{}: {e}", path.display()))?;
        self.step(|m| {
            if let Some(g) = m.generator_mut(id) {
                g.picture = Some(picture);
                g.set_choice("texture", "own");
            }
            Ok(())
        });
        Ok(())
    }
    /// Lets the limbs of a generator grow by chance, in place of those that were drawn.
    pub fn forget_drawn(self, id: GeneratorId) {
        self.step(|m| {
            if let Some(g) = m.generator_mut(id) {
                g.drawn.clear();
            }
            Ok(())
        });
    }
    /// What a reference could repeat.
    pub fn targets(self, id: GeneratorId) -> Vec<(GeneratorId, String)> {
        let mut model = (*self.model.get_untracked()).clone();
        let all: Vec<_> = (model.generators().iter())
            .map(|g| (g.id, g.name.clone()))
            .collect();
        let fits = |to: &(GeneratorId, String)| model.refer(id, Some(to.0)).is_ok();
        all.into_iter().filter(fits).collect()
    }
    pub fn rename(self, id: GeneratorId, name: &str) {
        let name: String = name.trim().chars().take(80).collect();
        if !name.is_empty() {
            self.step(|m| {
                if let Some(g) = m.generator_mut(id) {
                    g.name = name;
                }
                Ok(())
            });
        }
    }
    pub fn toggle(self, id: GeneratorId) {
        self.step(|m| {
            if let Some(g) = m.generator_mut(id) {
                g.hidden = !g.hidden;
            }
            Ok(())
        });
    }
    /// Another plant of the same kind, or other parts from one generator.
    pub fn reseed(self, id: Option<GeneratorId>) {
        self.step(|m| {
            // The names of all parts come from these numbers.
            match id.and_then(|id| m.generator_mut(id)) {
                Some(g) => g.seed = g.seed.wrapping_add(1),
                None => m.seed = m.seed.wrapping_add(1),
            }
            Ok(())
        });
    }

    pub fn can_undo(self) -> bool {
        self.history.with(|h| !h.past.is_empty())
    }
    pub fn can_redo(self) -> bool {
        self.history.with(|h| !h.future.is_empty())
    }
    fn travel(self, back: bool) {
        let now = self.now();
        let mut next = None;
        self.history.update(|h| {
            let (from, to) = if back {
                (&mut h.past, &mut h.future)
            } else {
                (&mut h.future, &mut h.past)
            };
            next = from.pop();
            if next.is_some() {
                to.push(now);
            }
            h.last = None;
        });
        if let Some(next) = next {
            self.show(next);
        }
    }

    /// Adds a preset where it fits: on the selected generator, or on the nearest one below it
    /// that can carry it.
    pub fn add(self, preset: usize, at: Option<Point>) {
        let model = self.model.get_untracked();
        let kind = PRESETS[preset].kind;
        let mut on = untrack(|| self.selected()).or_else(|| {
            let g = model.generators().iter().rev();
            g.clone()
                .find(|g| g.kind == Kind::Branch)
                .or(g.clone().next_back())
                .map(|g| g.id)
        });
        while let Some(g) = on.and_then(|id| model.generator(id)) {
            if kind.grows_on(g.kind) {
                return self.add_on(preset, g.id, at);
            }
            on = g.parent;
        }
        let text = "Leaves grow on branches. Add a branch first.";
        self.note.set(Some((true, text.into())));
    }
    fn add_on(self, preset: usize, on: GeneratorId, at: Option<Point>) {
        let mut added = None;
        self.step(|m| {
            let preset = &PRESETS[preset];
            let id = m.add(preset.kind, preset.name, on)?;
            if let Some(g) = m.generator_mut(id) {
                preset.apply(g);
                if let Some(at) = at {
                    g.at = [at.x, at.y];
                }
            }
            added = Some(id);
            Ok(())
        });
        if let Some(id) = added {
            self.select(id);
        }
    }

    /// What someone did in the hierarchy.
    pub fn apply(self, edit: Edit) {
        let id = |node: u64| GeneratorId(node as u32);
        match edit {
            Edit::Undo => self.travel(true),
            Edit::Redo => self.travel(false),
            Edit::Move(ids, by) => self.step(|m| {
                for node in ids {
                    if let Some(g) = m.generator_mut(id(node)) {
                        g.at = [g.at[0] + by.x, g.at[1] + by.y];
                    }
                }
                Ok(())
            }),
            Edit::Connect(link) => self.step(|m| m.move_to(id(link.to.node), id(link.from.node))),
            Edit::Disconnect(_) => {
                let text = "Every part grows on something. Lead the link to another parent.";
                self.note.set(Some((false, text.into())));
            }
            Edit::Delete(ids) => self.step(|m| {
                let ids: Vec<_> = ids.into_iter().map(id).collect();
                m.remove(&ids);
                Ok(())
            }),
            Edit::Duplicate(ids) => {
                let mut copies = Selection::new();
                self.step(|m| {
                    // What grows on another selected one is copied with that.
                    let tops: Vec<_> = (ids.iter().map(|&n| id(n)))
                        .filter(|&a| {
                            !(ids.iter().map(|&n| id(n))).any(|b| a != b && m.is_within(a, b))
                        })
                        .collect();
                    for top in tops {
                        copies.insert(u64::from(m.duplicate(top)?.0));
                    }
                    Ok(())
                });
                if !copies.is_empty() {
                    self.selection.set(copies);
                }
            }
            Edit::Add(preset, at) => self.add(preset, Some(at)),
            // From the output of a parent: the new one grows on it.
            Edit::AddConnected {
                kind,
                at,
                socket,
                input: false,
                ..
            } => self.add_on(kind, id(socket.node), Some(at)),
            // From the input of a part: the new one comes between it and its parent.
            Edit::AddConnected {
                kind, at, socket, ..
            } => {
                let mut added = None;
                self.step(|m| {
                    let parent = m.generator(id(socket.node)).and_then(|g| g.parent);
                    let parent = parent.ok_or(ModelError::Hierarchy("this has no parent"))?;
                    let new = m.add(PRESETS[kind].kind, PRESETS[kind].name, parent)?;
                    if let Some(g) = m.generator_mut(new) {
                        PRESETS[kind].apply(g);
                        g.at = [at.x, at.y];
                    }
                    m.move_to(id(socket.node), new)?;
                    added = Some(new);
                    Ok(())
                });
                if let Some(id) = added {
                    self.select(id);
                }
            }
            // Open items in `docs/status.md`.
            Edit::Paste(..)
            | Edit::Route(_)
            | Edit::Group(..)
            | Edit::Ungroup(_)
            | Edit::Comment(..)
            | Edit::SetComment(..)
            | Edit::Fold(_) => {}
        }
    }

    /// Bare ground.
    pub fn clear(self) {
        self.replace(Model::new("Untitled"), None);
    }
    /// Shows another model. The one before can be brought back with undo.
    pub fn replace(self, model: Model, file: Option<PathBuf>) {
        self.remember(self.now());
        let model = Rc::new(model);
        batch(|| {
            self.saved.set(model.clone());
            let first = model.generators().get(1).map(|g| u64::from(g.id.0));
            self.show(Revision { model, file });
            self.show_material(None);
            self.selection.set(first.into_iter().collect());
            self.camera.set(None);
        });
    }
    pub fn file(self) -> Option<PathBuf> {
        self.file.get_untracked()
    }
    pub fn open(self, path: &Path) -> Result<(), String> {
        let model = read(path)?;
        self.replace(model, Some(path.into()));
        Ok(())
    }
    pub fn save(self, path: &Path) -> Result<(), String> {
        let model = self.model.get_untracked();
        let text = model.to_json();
        if text.len() as u64 > LARGEST_FILE {
            // It could not be opened again.
            return Err("the pictures and meshes in this model are too large to save".into());
        }
        write(path, text.as_bytes())?;
        batch(|| {
            self.saved.set(model);
            self.file.set(Some(path.into()));
            let text = format!("Saved {}", path.display());
            self.note.set(Some((false, text)));
        });
        Ok(())
    }
}

/// Reads a file, unless it is far too large.
fn bytes(path: &Path) -> Result<Vec<u8>, String> {
    let named = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let size = std::fs::metadata(path).map_err(|e| named(&e))?.len();
    if size > LARGEST_FILE {
        return Err(named(&"this file is too large"));
    }
    std::fs::read(path).map_err(|e| named(&e))
}
fn text(path: &Path) -> Result<String, String> {
    String::from_utf8(bytes(path)?).map_err(|_| format!("{}: this is no text", path.display()))
}
/// Reads a model from a file.
pub fn read(path: &Path) -> Result<Model, String> {
    Model::from_json(&text(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes a file beside the old one and then takes its place, so that a full disk or a crash
/// leaves the old one whole.
pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.part", std::process::id()));
    let part = path.with_file_name(name);
    let written = std::fs::write(&part, bytes).and_then(|()| std::fs::rename(&part, path));
    written.map_err(|e| {
        let _ = std::fs::remove_file(&part);
        format!("{}: {e}", path.display())
    })
}

/// The ports of a kind: what it grows on, and what can grow on it.
fn ports(kind: Kind) -> (Vec<Port>, Vec<Port>) {
    let port = |name| vec![Port::named("growth", name)];
    (
        if kind == Kind::Tree {
            vec![]
        } else {
            port("on")
        },
        if kind.is_ground() {
            port("parts")
        } else {
            vec![]
        },
    )
}
/// The presets for the picker of the hierarchy.
pub fn node_types() -> Vec<astra::nodegraph::NodeType> {
    let types = PRESETS.iter().map(|p| {
        let (inputs, outputs) = ports(p.kind);
        astra::nodegraph::NodeType {
            category: p.kind.name().into(),
            title: p.name.into(),
            inputs,
            outputs,
        }
    });
    types.collect()
}

/// The size of a card with this title and these names of ports.
pub fn card(title: &str, inputs: &[&str], outputs: &[&str], picture: bool) -> Size {
    thread_local! {
        static CARDS: SplitCards = GraphStyle::resolve(&Styles::new(Theme::editor_dark()))
            .split
            .expect("the editor look has them");
    }
    CARDS.with(|c| c.size(title.chars().count(), inputs, outputs, picture))
}

/// The model as cards and links.
fn cards(model: &Model) -> Graph {
    let nodes = model.generators().iter().map(|g| {
        let (inputs, outputs) = ports(g.kind);
        let size = {
            let left: Vec<&str> = inputs.iter().map(|p| p.label.as_str()).collect();
            let right: Vec<&str> = outputs.iter().map(|p| p.label.as_str()).collect();
            card(&g.name, &left, &right, false)
        };
        Node {
            id: u64::from(g.id.0),
            rect: Rect::from_xywh(g.at[0], g.at[1], size.width, size.height),
            title: g.name.clone(),
            category: g.kind.name().into(),
            inputs,
            outputs,
            folded: true,
        }
    });
    let links = model.generators().iter().filter_map(|g| {
        let socket = |id: GeneratorId| Socket {
            node: u64::from(id.0),
            port: 0,
        };
        Some(Link {
            from: socket(g.parent?),
            to: socket(g.id),
        })
    });
    Graph::new(nodes.collect(), links.collect()).expect("a model is a sound hierarchy")
}

/// The colour of a kind or of links, by the name the hierarchy uses.
pub fn color(name: &str) -> astra::Color {
    let kind = Kind::ALL.into_iter().find(|k| k.name() == name);
    kind.map_or(super::design::GROWTH, |k| look(k).title)
}

#[cfg(test)]
mod tests {
    use super::*;
    use astra::Vec2;
    use tree_model::Value;
    use tree_model::examples::EXAMPLES;

    fn oak() -> Document {
        Document::new((EXAMPLES[0].model)())
    }
    fn preset(name: &str) -> usize {
        PRESETS.iter().position(|p| p.name == name).unwrap()
    }
    fn count(d: Document) -> usize {
        d.model.with(|m| m.generators().len())
    }

    #[test]
    fn pictures_come_from_files() {
        let folder = std::env::temp_dir().join(format!("astra-tree-own-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (bark, model) = (folder.join("bark.png"), folder.join("model.astree"));
        let photo = concat!(env!("CARGO_MANIFEST_DIR"), "/../tree-texture/files/oak.png");
        std::fs::copy(photo, &bark).unwrap();
        let d = oak();
        let before = d.model.get();
        // All but the tree itself and its knots, which have the bark of the trunk.
        let takes = before
            .generators()
            .iter()
            .filter(|g| g.takes_picture().is_some());
        let ids: Vec<_> = takes.map(|g| g.id).collect();
        assert_eq!(ids.len(), before.generators().len() - 2);
        for &id in &ids {
            d.picture(id, &bark).unwrap();
            let model = d.model.get();
            let g = model.generator(id).unwrap();
            assert!(g.texture().is_some());
        }
        assert_eq!(d.model.get().pictures().len(), ids.len());
        d.save(&model).unwrap();
        let again = read(&model).unwrap();
        assert_eq!(again, *d.model.get());
        // One for the bark of all branches, one for the leaves.
        assert_eq!(again.pictures().len(), 2);
        std::fs::write(&bark, "no picture").unwrap();
        let now = d.model.get();
        assert!(d.picture(ids[0], &bark).unwrap_err().contains("bark.png"));
        assert!(Rc::ptr_eq(&d.model.get(), &now));
        (0..ids.len()).for_each(|_| d.apply(Edit::Undo));
        assert_eq!(d.model.get(), before);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn everything_can_be_undone() {
        let d = oak();
        let before = d.model.get();
        let ids: Vec<u64> = d.graph.with(|g| g.nodes().iter().map(|n| n.id).collect());
        let bough = GeneratorId(ids[3] as u32);
        d.apply(Edit::Move([ids[1]].into(), Vec2::new(5., 5.)));
        d.apply(Edit::Duplicate([ids[3], ids[4]].into()));
        assert_eq!(count(d), 10 + 6, "a bough with all that is on it, once");
        d.apply(Edit::Delete([ids[3]].into()));
        assert_eq!(count(d), 10);
        d.select(GeneratorId(ids[1] as u32));
        d.add(preset("Trunk"), None);
        d.reseed(None);
        d.reset(GeneratorId(ids[1] as u32), "length");
        for _ in 0..6 {
            assert!(d.can_undo());
            d.apply(Edit::Undo);
        }
        assert!(!d.can_undo() && d.model.get() == before && !d.is_changed());
        for _ in 0..6 {
            d.apply(Edit::Redo);
        }
        assert!(!d.can_redo() && d.model.with(|m| m.generator(bough).is_none()));
    }

    #[test]
    fn a_drag_is_one_step() {
        let d = oak();
        let trunk = d.model.with(|m| m.generators()[1].id);
        for v in 1..20 {
            d.set(trunk, "length", |s| s.value = Some(Value::Number(v as f32)));
        }
        d.set(trunk, "radius", |s| s.value = Some(Value::Number(0.1)));
        d.apply(Edit::Undo);
        assert_eq!(d.model.with(|m| m.generators()[1].number("length")), 19.);
        d.apply(Edit::Undo);
        assert!(!d.can_undo());
    }

    #[test]
    fn links_change_the_parent() {
        let d = oak();
        let ids: Vec<u64> = d.graph.with(|g| g.nodes().iter().map(|n| n.id).collect());
        let link = |from, to| {
            Edit::Connect(Link {
                from: Socket {
                    node: from,
                    port: 0,
                },
                to: Socket { node: to, port: 0 },
            })
        };
        let parent = |d: Document, id: u64| {
            d.model
                .with(|m| m.generator(GeneratorId(id as u32)).unwrap().parent)
        };
        d.apply(link(ids[1], ids[4]));
        assert_eq!(parent(d, ids[4]), Some(GeneratorId(ids[1] as u32)));
        // A circle is refused, with a reason.
        d.apply(link(ids[2], ids[1]));
        assert!(d.note.get().is_some_and(|n| n.0));
        // Something new between the trunk and the boughs.
        d.apply(Edit::AddConnected {
            kind: preset("Boughs"),
            at: Point::ZERO,
            socket: Socket {
                node: ids[2],
                port: 0,
            },
            input: true,
            port: 0,
        });
        let between = d.selected().unwrap();
        assert_eq!(parent(d, ids[2]), Some(between));
        assert_eq!(
            parent(d, u64::from(between.0)),
            Some(GeneratorId(ids[1] as u32))
        );
    }

    #[test]
    fn leaves_look_for_a_branch() {
        let d = Document::new(Model::new("Empty"));
        d.add(preset("Leaves"), None);
        assert!(count(d) == 1 && d.note.get().is_some());
        d.add(preset("Trunk"), None);
        d.add(preset("Leaves"), None);
        d.add(preset("Needles"), None);
        // The second leaves go beside the first, as leaves do not grow on leaves.
        let parents = d
            .model
            .with(|m| m.generators().iter().map(|g| g.parent).collect::<Vec<_>>());
        assert_eq!(parents[2], parents[3]);
    }

    #[test]
    fn files_come_back() {
        let folder = std::env::temp_dir().join(format!("astra-tree-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("Old oak.astree");
        let d = oak();
        d.reseed(None);
        assert!(d.is_changed() && d.title() == "Oak •");
        d.save(&path).unwrap();
        assert!(!d.is_changed() && d.title() == "Old oak");
        let e = Document::new(Model::new("Empty"));
        e.open(&path).unwrap();
        assert_eq!(e.model.get(), d.model.get());
        // The model from before does not belong to the file.
        e.apply(Edit::Undo);
        assert!(e.file().is_none());
        assert!(e.open(&folder.join("missing")).is_err());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
