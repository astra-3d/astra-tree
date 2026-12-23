//! Materials in the editor: their nodes as cards, what can be done with them, and the panels
//! that show their settings.
use super::design::{Appearance, DOCK, Face, Sizes};
use super::details::{HEAD, TOOLS, block, capital, labelled, named, note, reset_button, split};
use super::document::{Document, Owner, card};
use super::grower::{Sketch, Sketches};
use super::parts::{Paint, Pins, Press};
use super::{icons, library, strip_button};
use astra::canvas::Selection;
use astra::layout::Align;
use astra::nodegraph::{Edit, Graph, GraphEditor, Link, NodeType, Port, Socket};
use astra::reactive::{batch, effect, memo, signal, untrack};
use astra::render::GpuLayer;
use astra::ui::Element;
use astra::widgets::{ColorPicker, ComboBox, Dynamic, Flex, Slider, TextField};
use astra::{Color, Insets, Point, Rect, Size};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use tree_mesh::Preview;
use tree_model::material::{Material, MaterialId, Node, NodeId, Step, Wire};
use tree_model::properties::{Holds, Property, SCANS};
use tree_model::{Generator, GeneratorId, Kind, Model, ModelError, Value};

/// Nodes that can be added, in groups.
pub const GROUPS: [(&str, &[Step]); 3] = [
    ("Surfaces", &[Step::Scan, Step::Own, Step::Plain]),
    ("Layers", &[Step::Blend, Step::Settle, Step::Adjust]),
    (
        "Masks",
        &[
            Step::Noise,
            Step::Place,
            Step::Part,
            Step::Marks,
            Step::Combine,
        ],
    ),
];
fn steps() -> impl Iterator<Item = Step> {
    GROUPS.iter().flat_map(|g| g.1).copied()
}

/// The look of a node.
pub const fn look(step: Step) -> Appearance {
    let (icon, accent, title) = match step {
        Step::Output => (icons::LAYERS, 0xD3A979, 0x7A4E2A),
        Step::Scan => (icons::SCAN, 0xE2B071, 0x8A5226),
        Step::Own => (icons::BRANCH, 0xD0A184, 0x6E4636),
        Step::Plain => (icons::PLAIN, 0xE6C15A, 0x7A5C10),
        Step::Blend => (icons::BLEND, 0x8BCE94, 0x3B744B),
        Step::Settle => (icons::SHELL, 0xA9C77A, 0x4E6A26),
        Step::Adjust => (icons::SUN, 0x79D0C0, 0x1F6E62),
        Step::Noise => (icons::DICE, 0xC3A6E8, 0x674A92),
        Step::Place => (icons::PLACE, 0x8FC1F0, 0x2F5F92),
        Step::Part => (icons::LEAF, 0x9AD08B, 0x2F6B4F),
        Step::Marks => (icons::MARKS, 0xF0B6C1, 0x8A3F52),
        Step::Combine => (icons::COMBINE, 0xB8C0CC, 0x4C5563),
    };
    Appearance {
        icon,
        accent: Color::from_hex(accent),
        title: Color::from_hex(title),
    }
}
const LAYER: Color = Color::from_hex(0xE2B071);
const MASK: Color = Color::from_hex(0xC9CED6);

fn wire(w: Wire) -> &'static str {
    match w {
        Wire::Layer => "layer",
        Wire::Mask => "mask",
    }
}
fn ports(step: Step) -> (Vec<Port>, Vec<Port>) {
    let inputs = step.inputs().iter();
    (
        inputs.map(|i| Port::named(wire(i.wire), i.label)).collect(),
        (step.output().into_iter())
            .map(|w| Port::named(wire(w), wire(w)))
            .collect(),
    )
}
/// The name of a node with the choice that says most about it.
fn title(node: &Node) -> String {
    let key = match node.step {
        Step::Scan => "scan",
        Step::Place | Step::Part => "where",
        Step::Combine => "how",
        _ => return node.step.name().into(),
    };
    format!("{}: {}", node.step.name(), node.choice(key))
}
fn size(step: Step, title: &str, folded: bool) -> Size {
    let inputs: Vec<&str> = step.inputs().iter().map(|i| i.label).collect();
    let outputs: Vec<&str> = step.output().into_iter().map(wire).collect();
    card(title, &inputs, &outputs, !folded)
}

/// The open material as cards and links.
pub fn cards(
    model: &Model,
    open: Option<MaterialId>,
    folded: &BTreeSet<(MaterialId, u64)>,
) -> Graph {
    let nodes = open.and_then(|id| model.material(id)).map(Material::nodes);
    let nodes = nodes.unwrap_or_default();
    let socket = |id: NodeId, port| Socket {
        node: u64::from(id.0),
        port,
    };
    let links = nodes.iter().flat_map(|n| {
        let inputs = n.step.inputs().iter().enumerate();
        inputs.filter_map(move |(port, input)| {
            Some(Link {
                from: socket(n.input(input.key)?, 0),
                to: socket(n.id, port),
            })
        })
    });
    let links = links.collect();
    let nodes = nodes.iter().map(|n| {
        let (inputs, outputs) = ports(n.step);
        let title = title(n);
        let id = u64::from(n.id.0);
        let folded = open.is_some_and(|open| folded.contains(&(open, id)));
        let size = size(n.step, &title, folded);
        astra::nodegraph::Node {
            id,
            rect: Rect::from_xywh(n.at[0], n.at[1], size.width, size.height),
            title,
            category: n.step.name().into(),
            inputs,
            outputs,
            folded,
        }
    });
    Graph::new(nodes.collect(), links).expect("a material is sound")
}

fn node_id(node: u64) -> NodeId {
    NodeId(node as u32)
}

/// What nodes make, ready to be shown.
pub type Pictures = Rc<BTreeMap<(MaterialId, u64), (Preview, GpuLayer)>>;

impl Document {
    /// What the pictures of the open material are painted from. It lies on the first generator
    /// that wears it, or on a branch.
    pub fn sketch(self) -> Option<Sketch> {
        let id = self.open.get()?;
        self.model.with(|m| {
            let mut material = m.material(id)?.clone();
            material.name.clear();
            let nodes: Vec<_> = material.nodes().iter().map(|n| n.id).collect();
            for node in nodes {
                material.node_mut(node)?.at = [0.; 2];
            }
            let mut wearers = m.generators().iter();
            let worn = wearers.find(|g| g.material == Some(id) && g.can_wear());
            let mut on = worn.cloned().or_else(|| {
                let mut other = Model::new("");
                let branch = other.add(Kind::Branch, "", other.root()).ok()?;
                other.generator(branch).cloned()
            })?;
            on.name.clear();
            on.at = [0.; 2];
            Some(Sketch { on, id, material })
        })
    }
    /// Puts pictures on the cards. Those that are the same as before stay where they are.
    pub fn hang(self, (id, previews): Sketches) {
        self.pictures.update(|all| {
            let before = std::mem::take(all);
            let new = previews.into_iter().map(|p| {
                let key = (id, u64::from(p.node.0));
                if let Some(same) = before.get(&key).filter(|b| b.0 == p) {
                    return (key, same.clone());
                }
                let pixels: Vec<Color> = (p.pixels.iter())
                    .map(|[r, g, b, a]| {
                        Color::from_rgb8(*r, *g, *b).with_alpha(f32::from(*a) / 255.)
                    })
                    .collect();
                let layer = GpuLayer::from_pixels(p.side as u32, p.side as u32, &pixels);
                (key, (p, layer))
            });
            *all = Rc::new(new.collect());
        });
    }
    /// Shows a material in place of the hierarchy, or the hierarchy again.
    pub fn show_material(self, id: Option<MaterialId>) {
        if self.open.get_untracked() == id {
            return;
        }
        batch(|| {
            self.open.set(id);
            let model = self.model.get_untracked();
            let folded = self.folded.get_untracked();
            self.nodes.set(Rc::new(cards(&model, id, &folded)));
            self.picked.set(Selection::new());
            self.node_camera.set(None);
        });
    }
    /// Shows the material of the selected branch or else any. If there is none, the branch
    /// gets one.
    pub fn show_some_material(self) {
        let model = self.model.get_untracked();
        let selected = untrack(|| self.selected()).and_then(|id| model.generator(id));
        let worn = selected.and_then(|g| g.material);
        let branch = selected.filter(|g| g.can_wear()).map(|g| g.id);
        let any = model.materials().first().map(Material::id);
        match (worn, branch, any) {
            (Some(id), ..) => self.show_material(Some(id)),
            (_, _, Some(id)) => self.show_material(Some(id)),
            (_, Some(branch), _) => self.new_material(branch),
            _ => {
                let text = "Select a branch or leaves with a texture first. They get a material that you can change.";
                self.note.set(Some((false, text.into())));
            }
        }
    }
    /// Lets a generator wear a material, or its texture again.
    pub fn wear(self, id: GeneratorId, material: Option<MaterialId>) {
        self.step(|m| {
            if let Some(g) = m.generator_mut(id) {
                g.material = material;
            }
            Ok(())
        });
    }
    /// A material that begins as what the generator looks like, and opens it.
    pub fn new_material(self, id: GeneratorId) {
        let mut made = None;
        self.step(|m| {
            let Some(g) = m.generator(id).filter(|g| g.can_wear()) else {
                return Ok(());
            };
            let texture = g.choice("texture");
            let leaf = g.kind == Kind::Leaf;
            let scanned = !leaf && SCANS.contains(&texture);
            let mut material = if scanned {
                Material::new(free_name(m, "Bark"))
            } else {
                Material::own(free_name(m, if leaf { "Leaf" } else { "Bark" }))
            };
            let scan = material.nodes()[1].id;
            let node = material.node_mut(scan).expect("a new one has a scan");
            if scanned {
                node.set("scan", Value::Text(texture.into()));
            }
            let [r, green, b] = g.color("color");
            node.set("tint", Value::Number(g.number("tint")));
            node.set("color", Value::Text(format!("#{r:02x}{green:02x}{b:02x}")));
            if !leaf {
                node.set("depth", Value::Number(g.number("relief")));
            }
            let new = m.add_material(material)?;
            if let Some(g) = m.generator_mut(id) {
                g.material = Some(new);
            }
            made = Some(new);
            Ok(())
        });
        if made.is_some() {
            self.show_material(made);
        }
    }
    /// A copy to change without the first one. The selected branch wears it from now on, if it
    /// wore the first.
    fn copy_material(self, id: MaterialId) {
        let branch = untrack(|| self.selected());
        let mut made = None;
        self.step(|m| {
            let Some(mut copy) = m.material(id).cloned() else {
                return Ok(());
            };
            copy.name = free_name(m, &copy.name);
            let new = m.add_material(copy)?;
            if let Some(g) = branch.and_then(|b| m.generator_mut(b))
                && g.material == Some(id)
            {
                g.material = Some(new);
            }
            made = Some(new);
            Ok(())
        });
        if made.is_some() {
            self.show_material(made);
        }
    }
    fn craft(self, change: impl FnOnce(&mut Material) -> Result<(), ModelError>) {
        let open = self.open.get_untracked();
        self.step(|m| match open.and_then(|id| m.material_mut(id)) {
            Some(material) => change(material),
            None => Ok(()),
        });
    }
    /// Puts the cards in order and shows all of them.
    pub fn arrange(self) {
        self.craft(|m| {
            m.arrange();
            Ok(())
        });
        self.node_camera.set(None);
    }
    /// The one node that is selected.
    fn node(self) -> Option<NodeId> {
        self.picked.with(|s| match (s.first(), s.len()) {
            (Some(&id), 1) => Some(node_id(id)),
            _ => None,
        })
    }
    /// Adds a node in the middle of what is seen, or below what is there.
    pub fn add_step(self, step: Step) {
        let view = self.node_view.get_untracked();
        let mut middle = view.map_or(Point::ZERO, |(r, camera)| camera.world(r, r.center()));
        let g = self.nodes.get_untracked();
        let card = |at: Point| Rect::from_xywh(at.x - 80., at.y - 45., 160., 90.);
        let meets = |a: Rect, b: Rect| {
            a.x() < b.max.x && b.x() < a.max.x && a.y() < b.max.y && b.y() < a.max.y
        };
        while g.nodes().iter().any(|n| meets(n.rect, card(middle))) {
            middle.y += 20.;
        }
        self.place(step, middle, |_, _| Ok(()));
    }
    fn place(
        self,
        step: Step,
        at: Point,
        connect: impl FnOnce(&mut Material, NodeId) -> Result<(), ModelError>,
    ) {
        let mut added = None;
        self.craft(|m| {
            let id = m.add(step)?;
            let node = m.node_mut(id).expect("just added");
            let size = size(step, &title(node), false);
            node.at = [at.x - size.width / 2., at.y - size.height / 2.];
            connect(m, id)?;
            added = Some(id);
            Ok(())
        });
        if let Some(id) = added {
            self.picked.set([u64::from(id.0)].into());
        }
    }
    /// What someone did with the nodes.
    pub fn weave(self, edit: Edit) {
        /// Leads a wire into the input that has this place.
        fn lead(
            m: &mut Material,
            to: NodeId,
            port: usize,
            from: Option<NodeId>,
        ) -> Result<(), ModelError> {
            let inputs = m.node(to).map(|n| n.step.inputs()).unwrap_or_default();
            match inputs.get(port) {
                Some(input) => m.connect(to, input.key, from),
                None => Ok(()),
            }
        }
        match edit {
            Edit::Undo | Edit::Redo => self.apply(edit),
            Edit::Move(ids, by) => self.craft(|m| {
                for id in ids {
                    if let Some(n) = m.node_mut(node_id(id)) {
                        n.at = [n.at[0] + by.x, n.at[1] + by.y];
                    }
                }
                Ok(())
            }),
            Edit::Connect(Link { from, to }) => {
                self.craft(|m| lead(m, node_id(to.node), to.port, Some(node_id(from.node))));
            }
            Edit::Disconnect(Link { to, .. }) => {
                self.craft(|m| lead(m, node_id(to.node), to.port, None));
            }
            Edit::Delete(ids) => self.craft(|m| {
                let ids: Vec<_> = ids.into_iter().map(node_id).collect();
                m.remove(&ids);
                Ok(())
            }),
            Edit::Duplicate(ids) => {
                let mut copies = Selection::new();
                self.craft(|m| {
                    let ids: Vec<_> = ids.into_iter().map(node_id).collect();
                    copies.extend(m.duplicate(&ids)?.into_iter().map(|id| u64::from(id.0)));
                    Ok(())
                });
                if !copies.is_empty() {
                    self.picked.set(copies);
                }
            }
            Edit::Add(kind, at) => {
                if let Some(step) = steps().nth(kind) {
                    self.place(step, at, |_, _| Ok(()));
                }
            }
            Edit::AddConnected {
                kind,
                at,
                socket,
                input,
                port,
            } => {
                let Some(step) = steps().nth(kind) else {
                    return;
                };
                let there = node_id(socket.node);
                self.place(step, at, |m, new| {
                    if input {
                        lead(m, there, socket.port, Some(new))
                    } else {
                        lead(m, new, port, Some(there))
                    }
                });
            }
            Edit::Fold(id) => {
                let Some(open) = self.open.get_untracked() else {
                    return;
                };
                batch(|| {
                    self.folded.update(|f| {
                        if !f.remove(&(open, id)) {
                            f.insert((open, id));
                        }
                    });
                    let model = self.model.get_untracked();
                    let folded = self.folded.get_untracked();
                    self.nodes.set(Rc::new(cards(&model, Some(open), &folded)));
                });
            }
            // Materials have none of these.
            Edit::Paste(..)
            | Edit::Route(_)
            | Edit::Group(..)
            | Edit::Ungroup(_)
            | Edit::Comment(..)
            | Edit::SetComment(..) => {}
        }
    }
}

/// `name`, or the same with the first number that is free.
fn free_name(model: &Model, name: &str) -> String {
    let taken = |name: &str| model.materials().iter().any(|m| m.name == name);
    let base = name.trim_end_matches(|c: char| c.is_ascii_digit()).trim();
    let base = if base.is_empty() { "Bark" } else { base };
    let mut out = base.to_string();
    let mut n = 2;
    while taken(&out) {
        out = format!("{base} {n}");
        n += 1;
    }
    out
}

/// The nodes of the open material.
pub fn canvas(document: Document) -> Element {
    let types = steps().map(|step| {
        let (inputs, outputs) = ports(step);
        NodeType {
            category: step.name().into(),
            title: step.name().into(),
            inputs,
            outputs,
        }
    });
    let find = |name: &str| Step::ALL.into_iter().find(|s| s.name() == name);
    let editor = GraphEditor::new(
        document.nodes,
        document.node_camera,
        document.picked,
        move |list, node, area| {
            document.pictures.with(|all| {
                let key = document.open.get_untracked().map(|open| (open, node.id));
                if let Some((_, layer)) = key.and_then(|key| all.get(&key)) {
                    list.layer(area, layer.clone());
                }
            });
        },
        move |edit| document.weave(edit),
    )
    .node_types(types.collect())
    .custom_picker(move |cx, offers| {
        let at = cx.pointer().filter(|p| cx.rect().contains(*p));
        let at = at.unwrap_or(cx.rect().center());
        let anchor = Rect::from_xywh(at.x, at.y, 1., 1.);
        let offers = offers.into_iter().filter_map(|(kind, edit)| {
            let step = steps().nth(kind)?;
            Some((step.name(), look(step), edit))
        });
        library::picker(cx, anchor, offers, "Search the nodes", move |edit| {
            document.weave(edit);
        });
    })
    .colors(move |name| {
        Some(match name {
            "layer" => LAYER,
            "mask" => MASK,
            _ => look(find(name)?).title,
        })
    })
    .icons(move |node| Some(look(find(&node.category)?).icon))
    .straight_links(signal(false))
    .view(document.node_view)
    .history(
        memo(move || document.can_undo()),
        memo(move || document.can_redo()),
    );
    Element::new(editor).clip(true)
}

/// The name of a material, over what can be done with it as a whole.
pub fn about(document: Document, id: MaterialId) -> Element {
    let material = untrack(|| document.model.with(|m| m.material(id).cloned()));
    let Some(material) = material else {
        return Paint::with(|_| {});
    };
    let name = signal(material.name.clone());
    let at = |back: f32| {
        move |r: Rect| Rect::from_xywh(r.max.x - 12. - back * 30., r.y() + HEAD + 5., 22., 22.)
    };
    Pins::layout()
        .at(
            |r| r,
            Paint::with(move |pen| {
                let r = pen.rect();
                let look = look(Step::Output);
                let (x, m) = (r.x(), r.y() + HEAD / 2.);
                let (bright, recess) = (pen.bright(), pen.tones.recess);
                pen.fill(Rect::from_xywh(x + 12., m - 15., 30., 30.), 4., look.title);
                pen.icon(look.icon, x + 27., m, 20., bright);
                let bar = Rect::from_xywh(x + 8., r.y() + HEAD, r.width() - 16., TOOLS);
                pen.fill(bar, 3., recess);
                let worn = document.model.with(|m| {
                    let all = m.generators().iter();
                    let worn = all.filter(|g| g.material == Some(id));
                    worn.map(|g| g.name.clone()).collect::<Vec<_>>()
                });
                let text = if worn.is_empty() {
                    "Material that nothing wears".into()
                } else {
                    format!("Material of {}", worn.join(", "))
                };
                let room = bar.width() - 24. - 60.;
                let y = bar.center().y;
                pen.fit(bar.x() + 10., y, room, &text, Face::Small, look.accent);
            }),
        )
        .at(
            |r| Rect::from_xywh(r.x() + 52., r.y() + 13., r.width() - 60., 26.),
            TextField::new(name)
                .on_submit(move |text| {
                    let name: String = text.trim().chars().take(80).collect();
                    if !name.is_empty() {
                        document.craft(|m| {
                            m.name = name;
                            Ok(())
                        });
                    }
                })
                .named("Name of the material"),
        )
        .at(
            at(2.),
            strip_button(
                "Copy it for the selected generator",
                icons::BACKUP,
                move |_| {
                    document.copy_material(id);
                },
            ),
        )
        .at(
            at(1.),
            strip_button("Delete the material", icons::TRASH, move |_| {
                document.step(|m| {
                    m.remove_material(id);
                    Ok(())
                });
            }),
        )
        .build()
}

/// The settings of the node that is selected.
pub fn sheet(document: Document, id: MaterialId, sizes: Sizes) -> Element {
    let node = untrack(|| {
        let node = document.node()?;
        let model = document.model.get();
        model.material(id)?.node(node).cloned()
    });
    let Some(node) = node else {
        let text = note("Select one node to see its settings.");
        return Flex::column().cross_align(Align::Fill).with([text]);
    };
    let step = node.step;
    let heading = Pins::layout().height(sizes.section).at(
        |r| r,
        Paint::with(move |pen| {
            let r = pen.rect();
            let (header, bright) = (pen.tones.header, pen.bright());
            let look = look(step);
            pen.fill(r, 0., header);
            pen.icon(look.icon, r.x() + 20., r.center().y, 16., look.accent);
            pen.text(r.x() + 36., r.center().y, step.name(), Face::Strong, bright);
        }),
    );
    let mut out = vec![heading.build()];
    if step.properties().is_empty() {
        out.push(note("What leads here is what the branch looks like."));
    }
    let owner = (id, node.id);
    let mut rows = Vec::new();
    for p in step.properties() {
        rows.push(row(document, owner, &node, p, sizes));
        if matches!(p.holds, Holds::Color(_)) {
            rows.push(color(document, owner, &node, p));
        }
    }
    out.push(
        Flex::column()
            .cross_align(Align::Fill)
            .padding(Insets::symmetric(0., 2.))
            .with(rows),
    );
    Flex::column().cross_align(Align::Fill).with(out)
}

/// Keeps a setting equal to what `read` makes of the signals in it.
fn keep(
    document: Document,
    (material, node): (MaterialId, NodeId),
    key: &'static str,
    read: impl Fn() -> Value + 'static,
) {
    // The first time only finds out what it depends on.
    let mut started = false;
    effect(move || {
        let value = read();
        if std::mem::replace(&mut started, true) {
            untrack(|| {
                document.adjust(Owner::Node(material, node), key, |m| {
                    if let Some(n) = m.material_mut(material).and_then(|m| m.node_mut(node)) {
                        n.set(key, value);
                    }
                });
            });
        }
    });
}

fn row(
    document: Document,
    owner: (MaterialId, NodeId),
    node: &Node,
    p: &'static Property,
    sizes: Sizes,
) -> Element {
    let key = p.key;
    let now = move |read: fn(&Node, &str) -> [u8; 3]| {
        document.model.with(|m| {
            let node = m.material(owner.0).and_then(|m| m.node(owner.1));
            node.map(|n| read(n, key)).unwrap_or_default()
        })
    };
    let editor: Element = match p.holds {
        Holds::Number {
            range,
            decimals,
            unit,
            ..
        } => {
            let value = signal(f64::from(node.number(key)));
            keep(document, owner, key, move || {
                Value::Number(value.get() as f32)
            });
            Slider::new(p.label, value, f64::from(range.0)..=f64::from(range.1))
                .precision(decimals)
                .step(0.1_f64.powi(decimals as i32))
                .unit(unit)
                .unlabelled()
                .into()
        }
        Holds::Choice(names) => {
            let place = names.iter().position(|n| *n == node.choice(key));
            let value = signal(place.unwrap_or(0));
            let mut started = false;
            effect(move || {
                let name = names[value.get().min(names.len() - 1)];
                if std::mem::replace(&mut started, true) {
                    // The card says it too, so all of it is shown again.
                    untrack(|| {
                        document.craft(|m| {
                            if let Some(n) = m.node_mut(owner.1) {
                                n.set(key, Value::Text(name.into()));
                            }
                            Ok(())
                        });
                    });
                }
            });
            let names: Vec<String> = names.iter().map(|n| capital(n)).collect();
            ComboBox::new(names, value).named(p.label).into()
        }
        // It has a line of its own, below this one.
        Holds::Color(_) => Paint::with(move |pen| {
            let r = pen.rect();
            let [red, green, blue] = now(Node::color);
            let edge = pen.styles.palette.field_border;
            pen.frame(r, 3., Color::from_rgb8(red, green, blue), edge);
        }),
    };
    let differs = memo(move || {
        document.model.with(|m| {
            let node = m.material(owner.0).and_then(|m| m.node(owner.1));
            node.is_some_and(|n| n.differs(key))
        })
    });
    Pins::layout()
        .height(sizes.row)
        .at(|r| r, named(p, sizes))
        .at(
            move |r| {
                let x = split(r, sizes) + 8.;
                Rect::from_xywh(x, r.center().y - 11., r.max.x - 26. - x, 22.)
            },
            editor,
        )
        .at(
            |r| Rect::from_xywh(r.max.x - 24., r.center().y - 10., 20., 20.),
            reset_button(p, differs, move || {
                document.craft(|m| {
                    if let Some(n) = m.node_mut(owner.1) {
                        n.reset(key);
                    }
                    Ok(())
                });
            }),
        )
        .build()
}
fn color(
    document: Document,
    owner: (MaterialId, NodeId),
    node: &Node,
    p: &'static Property,
) -> Element {
    let [r, g, b] = node.color(p.key);
    let value = signal(Color::from_rgb8(r, g, b));
    keep(document, owner, p.key, move || {
        let [r, g, b, _] = value.get().to_rgba8();
        Value::Text(format!("#{r:02x}{g:02x}{b:02x}"))
    });
    block(ColorPicker::new(p.label, value))
}

/// What a branch wears: its texture or a material, which can be opened from here.
pub fn worn(document: Document, g: &Generator, sizes: Sizes) -> Element {
    let (id, now) = (g.id, g.material);
    let all: Vec<_> = untrack(|| {
        document.model.with(|m| {
            let all = m.materials().iter();
            all.map(|m| (m.id(), m.name.clone())).collect()
        })
    });
    let place = all.iter().position(|m| Some(m.0) == now);
    let value = signal(place.map_or(0, |i| i + 1));
    let mut names = vec!["None, only a texture".to_string()];
    names.extend(all.iter().map(|m| m.1.clone()));
    names.push("New material…".into());
    let mut started = false;
    effect(move || {
        let to = value.get();
        if std::mem::replace(&mut started, true) {
            untrack(|| match to.checked_sub(1) {
                None => document.wear(id, None),
                Some(i) if i < all.len() => document.wear(id, Some(all[i].0)),
                Some(_) => document.new_material(id),
            });
        }
    });
    let choice = ComboBox::new(names, value).named("Material");
    let open = Press::new(
        "Change the nodes of this material",
        Size::new(20., 20.),
        |pen, state| {
            if !state.disabled {
                let r = pen.rect();
                let ink = if state.hovered {
                    pen.bright()
                } else {
                    pen.ink()
                };
                pen.icon(icons::GRAPH, r.center().x, r.center().y, 16., ink);
            }
        },
        move |_| document.show_material(now),
    )
    .disabled(now.is_none());
    Pins::layout()
        .height(sizes.row + 8.)
        .at(|r| r, labelled("Material", choice, sizes))
        .at(
            |r| Rect::from_xywh(r.max.x - 25., r.center().y - 10., 20., 20.),
            open.tip(),
        )
        .build()
}

/// A button that puts the cards in order, while a material is open.
pub fn arrange_button(document: Document) -> Element {
    Dynamic::new(
        move || document.open.get().is_some(),
        move |open| {
            if !open {
                return Paint::with(|_| {});
            }
            strip_button("Put the nodes in order", icons::GRAPH, move |_| {
                document.arrange();
            })
        },
    )
    .into()
}

/// The two pages of the dock below the viewport.
pub fn tab(document: Document, material: bool) -> Element {
    let (name, icon) = if material {
        ("Material", icons::LAYERS)
    } else {
        ("Hierarchy", icons::GRAPH)
    };
    let width = if material { 104. } else { 128. };
    let on = memo(move || document.open.get().is_some() == material);
    Press::new(
        name,
        Size::new(width, DOCK),
        move |pen, state| {
            let r = pen.rect();
            let (tones, y) = (pen.tones, r.center().y);
            if state.on {
                let panel = pen.styles.palette.anchors.surface;
                pen.fill(r, 3., panel);
                let line = Rect::from_xywh(r.x() + 2., r.y(), r.width() - 4., 2.);
                pen.fill(line, 0., tones.line);
            } else if state.hovered {
                pen.fill(r, 3., tones.hover);
            }
            let ink = if state.on || state.hovered {
                pen.bright()
            } else {
                pen.dim()
            };
            pen.icon(icon, r.x() + 16., y, 16., ink);
            pen.text(r.x() + 31., y, name, Face::Strong, ink);
        },
        move |_| {
            if !material {
                document.show_material(None);
            } else if document.open.get_untracked().is_none() {
                document.show_some_material();
            }
        },
    )
    .on(on)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use astra::Vec2;
    use astra::ui::Ui;
    use std::time::Duration;
    use tree_model::examples::EXAMPLES;

    fn sakura() -> Document {
        let example = EXAMPLES.iter().find(|e| e.name == "Sakura").unwrap();
        Document::new((example.model)())
    }
    fn kind(step: Step) -> usize {
        steps().position(|s| s == step).unwrap()
    }
    fn open(d: Document) -> Material {
        let id = d.open.get().unwrap();
        d.model.with(|m| m.material(id).cloned().unwrap())
    }

    #[test]
    fn titles_can_be_read() {
        for step in Step::ALL {
            let look = look(step);
            assert!(Color::WHITE.contrast(look.title) >= 4.5, "{step:?}");
            assert!(look.accent.contrast(Color::from_hex(0x303030)) >= 4.5);
        }
    }

    #[test]
    fn every_node_can_be_added_once() {
        assert_eq!(steps().count(), Step::ALL.len() - 1);
        assert!(Step::ALL[1..].iter().all(|s| steps().any(|o| o == *s)));
    }

    #[test]
    fn nodes_are_added_connected_and_taken_away() {
        let d = sakura();
        let before = d.model.get();
        d.show_some_material();
        let start = open(d);
        let output = start.output().clone();
        let last = output.input("layer").unwrap();
        let socket = |id: NodeId, port| Socket {
            node: u64::from(id.0),
            port,
        };
        // From the output of a node, and then on to the end.
        d.weave(Edit::AddConnected {
            kind: kind(Step::Adjust),
            at: Point::ZERO,
            socket: socket(last, 0),
            input: false,
            port: 0,
        });
        let new = d.node().unwrap();
        assert_eq!(open(d).node(new).unwrap().input("layer"), Some(last));
        let link = Link {
            from: socket(new, 0),
            to: socket(output.id, 0),
        };
        d.weave(Edit::Connect(link));
        assert_eq!(open(d).output().input("layer"), Some(new));
        // Into an input.
        d.weave(Edit::AddConnected {
            kind: kind(Step::Noise),
            at: Point::ZERO,
            socket: socket(new, 1),
            input: true,
            port: 0,
        });
        assert_eq!(open(d).node(new).unwrap().input("mask"), d.node());
        d.weave(Edit::Duplicate([u64::from(new.0)].into()));
        assert!(d.node().is_some_and(|n| n != new));
        d.weave(Edit::Disconnect(link));
        assert_eq!(open(d).output().input("layer"), None);
        d.weave(Edit::Delete(
            [u64::from(new.0), u64::from(output.id.0)].into(),
        ));
        assert!(open(d).node(new).is_none() && open(d).node(output.id).is_some());
        // A circle is refused, with a reason.
        let first = start.order()[0].id;
        let blend = (start.nodes().iter()).find(|n| n.step == Step::Blend);
        let blend = blend.unwrap().id;
        d.weave(Edit::Connect(Link {
            from: socket(blend, 0),
            to: socket(blend, 0),
        }));
        assert!(d.note.get().is_some_and(|n| n.0) && first != blend);
        for _ in 0..6 {
            d.weave(Edit::Undo);
        }
        assert!(d.model.get() == before && !d.can_undo());
    }

    #[test]
    fn new_nodes_cover_no_others() {
        let d = sakura();
        d.show_some_material();
        d.add_step(Step::Noise);
        d.add_step(Step::Noise);
        let places: Vec<_> = open(d).nodes().iter().map(|n| n.at).collect();
        let [.., a, b] = places[..] else { panic!() };
        assert!((a[1] - b[1]).abs() > 40., "{a:?} {b:?}");
    }

    #[test]
    fn only_what_is_seen_grows_the_plant_again() {
        let d = sakura();
        d.show_some_material();
        let job = d.job();
        let id = d.open.get().unwrap();
        let all = open(d).nodes().iter().map(|n| u64::from(n.id.0)).collect();
        d.weave(Edit::Move(all, Vec2::new(9., 9.)));
        d.weave(Edit::Add(kind(Step::Scan), Point::ZERO));
        assert!(d.job() == job, "it leads nowhere");
        let scan = open(d).order()[0].id;
        d.adjust(Owner::Node(id, scan), "size", |m| {
            let node = m.material_mut(id).and_then(|m| m.node_mut(scan));
            node.unwrap().set("size", Value::Number(3.));
        });
        assert!(d.job() != job);
    }

    #[test]
    fn a_branch_gets_a_material_of_its_own() {
        let d = Document::new((EXAMPLES[0].model)());
        let trunk = d.selected().unwrap();
        let worn = || d.model.with(|m| m.generator(trunk).unwrap().material);
        d.show_some_material();
        let first = worn().unwrap();
        assert_eq!(d.open.get(), Some(first));
        let texture = d.model.with(|m| {
            let g = m.generator(trunk).unwrap();
            g.choice("texture").to_string()
        });
        assert_eq!(open(d).nodes()[1].choice("scan"), texture);
        d.copy_material(first);
        assert!(worn() != Some(first) && d.open.get() == worn());
        assert_eq!(open(d).name, "Bark 2");
        // The page closes with its material.
        d.weave(Edit::Undo);
        assert!(d.open.get().is_none() && worn() == Some(first));
        d.weave(Edit::Undo);
        assert!(worn().is_none());
    }

    #[test]
    fn leaves_get_one_that_looks_the_same() {
        let d = Document::new((EXAMPLES[0].model)());
        let leaves = d.model.with(|m| {
            let mut all = m.generators().iter();
            all.find(|g| g.kind == Kind::Leaf).unwrap().id
        });
        d.select(leaves);
        d.new_material(leaves);
        let material = open(d);
        assert_eq!(material.name, "Leaf");
        assert_eq!(material.nodes()[1].step, Step::Own);
        let g = d.model.with(|m| m.generator(leaves).cloned().unwrap());
        assert_eq!(material.nodes()[1].number("tint"), g.number("tint"));
        assert_eq!(material.nodes()[1].color("color"), g.color("color"));
        assert!(material.replaces(g.kind, "tint") && !material.replaces(g.kind, "texture"));
    }

    /// Cards in order do not lie on each other, with their pictures.
    #[test]
    fn arranged_cards_have_room() {
        for example in EXAMPLES {
            let model = (example.model)();
            for m in model.materials() {
                let graph = cards(&model, Some(m.id()), &BTreeSet::new());
                let all = graph.nodes();
                for (i, a) in all.iter().enumerate() {
                    assert!(!a.folded);
                    let other = all[..i].iter().find(|b| {
                        let (a, b) = (a.rect, b.rect);
                        a.x() < b.max.x && b.x() < a.max.x && a.y() < b.max.y && b.y() < a.max.y
                    });
                    assert!(
                        other.is_none(),
                        "{} on {:?}",
                        a.title,
                        other.map(|o| &o.title)
                    );
                }
            }
        }
    }

    #[test]
    fn cards_show_what_nodes_make() {
        let d = sakura();
        d.show_some_material();
        let id = d.open.get_untracked().unwrap();
        let paint = || super::super::grower::sketch(&d.sketch().unwrap());
        d.hang(paint());
        let first = d.pictures.get_untracked();
        let nodes = open(d).nodes().to_vec();
        assert_eq!(first.len(), nodes.len());

        // Moving a card asks for nothing new, a setting does, and what does not change stays.
        let asked = d.sketch();
        d.craft(|m| {
            m.arrange();
            m.node_mut(nodes[1].id).unwrap().at = [-900., 7.];
            Ok(())
        });
        assert!(d.sketch() == asked);
        let noise = nodes.iter().find(|n| n.step == Step::Noise).unwrap().id;
        d.craft(|m| {
            m.node_mut(noise).unwrap().set("amount", Value::Number(0.9));
            Ok(())
        });
        assert!(d.sketch() != asked);
        d.hang(paint());
        let then = d.pictures.get_untracked();
        let same = |n: NodeId| {
            let key = (id, u64::from(n.0));
            first[&key].1 == then[&key].1
        };
        assert!(!same(noise));
        assert!(nodes.iter().any(|n| same(n.id)));

        // A folded card is lower, and unfolds again.
        let card = u64::from(noise.0);
        let height = || d.nodes.with(|g| g.node(card).unwrap().rect.height());
        let high = height();
        d.weave(Edit::Fold(card));
        assert!(height() < high);
        d.weave(Edit::Fold(card));
        assert_eq!(height(), high);
    }

    /// The panels for every kind of node can be built, and all controls have names.
    #[test]
    fn settings_of_every_node_are_shown() {
        let d = sakura();
        d.show_some_material();
        for kind in 0..steps().count() {
            d.weave(Edit::Add(kind, Point::ZERO));
        }
        let id = d.open.get().unwrap();
        for node in open(d).nodes() {
            d.picked.set([u64::from(node.id.0)].into());
            let page = Flex::column().with([
                about(d, id),
                sheet(d, id, super::super::design::WIDE),
                canvas(d),
            ]);
            let mut ui = Ui::new(astra::text::FontSystem::new(), page);
            ui.set_size(Size::new(400., 900.));
            ui.frame(Duration::ZERO);
            let tree = ui.access_tree();
            let label = |name: &str| tree.nodes.iter().any(|n| n.label.as_deref() == Some(name));
            for p in node.step.properties() {
                assert!(label(p.label), "{} of {:?}", p.label, node.step);
            }
        }
    }
}
