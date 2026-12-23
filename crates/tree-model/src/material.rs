//! Materials: bark and other surfaces as nodes, each of which hands on a layer or a mask.
use crate::model::{Setting, Value};
use crate::properties::{Holds, Property, SCANS, parse_color};
use crate::{Kind, ModelError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What runs through a wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wire {
    /// A surface: colour, height and roughness of every place.
    Layer,
    /// How much of something there is at every place, from 0 to 1.
    Mask,
}

/// What a node does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    /// The finished surface. A material has exactly one.
    Output,
    /// A scan, laid from pieces so that it neither repeats nor stretches.
    Scan,
    /// The texture that the generator has itself: its bark, or the picture of its leaves.
    Own,
    /// One colour, smooth or with a grain: soil, paint, bare wood.
    Plain,
    /// Two layers, of which the higher one is seen.
    Blend,
    /// A layer that settles on another from its lowest places up: moss, earth, snow.
    Settle,
    /// A layer with other colours, depth or shine.
    Adjust,
    /// Patches by chance.
    Noise,
    /// Certain places of the plant: its foot, its cracks, its upper side.
    Place,
    /// Certain places of a leaf: its edge, its tip, its middle.
    Part,
    /// Short lines across the bark, as on cherries and birches.
    Marks,
    /// Two masks as one.
    Combine,
}

/// Something that a node takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Input {
    /// Its name in files. Never changes once released.
    pub key: &'static str,
    /// Its name in the editor.
    pub label: &'static str,
    /// What fits.
    pub wire: Wire,
}
const fn input(key: &'static str, label: &'static str, wire: Wire) -> Input {
    Input { key, label, wire }
}

/// Values of `where`: the places that [`Step::Place`] finds.
pub const PLACES: &[&str] = &["foot", "cracks", "ridges", "up", "hollows"];
/// Values of `where`: the places that [`Step::Part`] finds.
pub const PARTS: &[&str] = &["edge", "tip", "middle"];
/// Values of `how`: what [`Step::Combine`] does with two masks.
pub const COMBINES: &[&str] = &["both", "either", "without"];

const NODE: &str = "Node";
const SCAN: [Property; 6] = [
    Property::of((NODE, "scan", "Scan"), Holds::Choice(SCANS), "The surface."),
    Property::number(
        (NODE, "tint", "Tint"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "How much of its own colour gives way to the one below.",
    ),
    Property::of(
        (NODE, "color", "Colour"),
        Holds::Color("#6e5741"),
        "The colour that the tint brings.",
    ),
    Property::number(
        (NODE, "even", "Evenness"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "How much differences between its colours fade. At 1 only light and dark are left.",
    ),
    Property::number(
        (NODE, "size", "Size"),
        1.0,
        (0.1, 10.0),
        (2, "×"),
        "How large its cracks are.",
    ),
    Property::number(
        (NODE, "depth", "Depth"),
        1.0,
        (0.0, 4.0),
        (2, "×"),
        "How deep its cracks are.",
    ),
];
const OWN: [Property; 3] = [
    Property::number(
        (NODE, "tint", "Tint"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "How much of its own colour gives way to the one below.",
    ),
    Property::of(
        (NODE, "color", "Colour"),
        Holds::Color("#6e5741"),
        "The colour that the tint brings.",
    ),
    Property::number(
        (NODE, "depth", "Depth"),
        1.0,
        (0.0, 4.0),
        (2, "×"),
        "How deep its cracks or its veins are.",
    ),
];
const PLAIN: [Property; 3] = [
    Property::of(
        (NODE, "color", "Colour"),
        Holds::Color("#4a3a2c"),
        "The colour of the surface.",
    ),
    Property::number(
        (NODE, "rough", "Roughness"),
        0.95,
        (0.0, 1.0),
        (2, ""),
        "Low ones shine as if they were wet.",
    ),
    Property::number(
        (NODE, "grain", "Grain"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How crumbly it is.",
    ),
];
const BLEND: [Property; 2] = [
    Property::number(
        (NODE, "share", "Share"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "How much of the second layer there is. A mask says where.",
    ),
    Property::number(
        (NODE, "soft", "Softness"),
        0.2,
        (0.0, 1.0),
        (2, ""),
        "From sharp edges, where the higher layer covers the other, to a fade.",
    ),
];
const SETTLE: [Property; 2] = [
    Property::number(
        (NODE, "amount", "Amount"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "From the deepest cracks alone to everything. A mask says where.",
    ),
    Property::number(
        (NODE, "thick", "Thickness"),
        12.0,
        (0.0, 100.0),
        (0, " mm"),
        "How far it stands out at most.",
    ),
];
const ADJUST: [Property; 4] = [
    Property::number(
        (NODE, "light", "Brightness"),
        1.0,
        (0.0, 3.0),
        (2, "×"),
        "Darker or lighter.",
    ),
    Property::number(
        (NODE, "colorful", "Saturation"),
        1.0,
        (0.0, 2.0),
        (2, "×"),
        "From grey to vivid.",
    ),
    Property::number(
        (NODE, "depth", "Depth"),
        1.0,
        (0.0, 4.0),
        (2, "×"),
        "Flatter or deeper.",
    ),
    Property::number(
        (NODE, "rough", "Roughness"),
        1.0,
        (0.0, 2.0),
        (2, "×"),
        "Shinier or duller.",
    ),
];
const NOISE: [Property; 3] = [
    Property::number(
        (NODE, "size", "Size"),
        0.3,
        (0.01, 10.0),
        (2, " m"),
        "How far it is from one patch to the next.",
    ),
    Property::number(
        (NODE, "amount", "Amount"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "How much the patches cover.",
    ),
    Property::number(
        (NODE, "soft", "Softness"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How wide their edges are.",
    ),
];
const PLACE: [Property; 3] = [
    Property::of(
        (NODE, "where", "Where"),
        Holds::Choice(PLACES),
        "At the foot of the trunk, deep in the bark, on its ridges, on upper sides, or between roots and limbs.",
    ),
    Property::number(
        (NODE, "amount", "Amount"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "How far it reaches.",
    ),
    Property::number(
        (NODE, "soft", "Softness"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How wide its edge is.",
    ),
];
const PART: [Property; 3] = [
    Property::of(
        (NODE, "where", "Where"),
        Holds::Choice(PARTS),
        "Along the edge, toward the tip, or in the middle. Bark has none of them.",
    ),
    Property::number(
        (NODE, "amount", "Amount"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "How far it reaches.",
    ),
    Property::number(
        (NODE, "soft", "Softness"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How wide its edge is.",
    ),
];
const MARKS: [Property; 4] = [
    Property::number(
        (NODE, "size", "Length"),
        0.08,
        (0.005, 2.0),
        (3, " m"),
        "How far a line runs around the trunk.",
    ),
    Property::number(
        (NODE, "thin", "Thinness"),
        8.0,
        (1.0, 40.0),
        (1, "×"),
        "How much longer than high they are.",
    ),
    Property::number(
        (NODE, "amount", "Amount"),
        0.35,
        (0.0, 1.0),
        (2, ""),
        "How much they cover.",
    ),
    Property::number(
        (NODE, "soft", "Softness"),
        0.2,
        (0.0, 1.0),
        (2, ""),
        "How wide their edges are.",
    ),
];
const COMBINE: [Property; 1] = [Property::of(
    (NODE, "how", "How"),
    Holds::Choice(COMBINES),
    "Where both are, where either is, or the first without the second.",
)];

impl Step {
    /// Every kind of node.
    pub const ALL: [Self; 12] = [
        Self::Output,
        Self::Scan,
        Self::Own,
        Self::Plain,
        Self::Blend,
        Self::Settle,
        Self::Adjust,
        Self::Noise,
        Self::Place,
        Self::Part,
        Self::Marks,
        Self::Combine,
    ];
    /// Its name in the editor.
    pub fn name(self) -> &'static str {
        match self {
            Self::Output => "Output",
            Self::Scan => "Scan",
            Self::Own => "Own texture",
            Self::Plain => "Plain",
            Self::Blend => "Blend",
            Self::Settle => "Settle",
            Self::Adjust => "Adjust",
            Self::Noise => "Noise",
            Self::Place => "Place",
            Self::Part => "Leaf part",
            Self::Marks => "Marks",
            Self::Combine => "Combine",
        }
    }
    /// What it takes, from the top down.
    pub fn inputs(self) -> &'static [Input] {
        use Wire::{Layer, Mask};
        const OUTPUT: &[Input] = &[input("layer", "Surface", Layer)];
        const BLEND: &[Input] = &[
            input("first", "First", Layer),
            input("second", "Second", Layer),
            input("mask", "Mask", Mask),
        ];
        const SETTLE: &[Input] = &[
            input("on", "Ground", Layer),
            input("top", "On top", Layer),
            input("mask", "Mask", Mask),
        ];
        const ADJUST: &[Input] = &[input("layer", "Layer", Layer), input("mask", "Mask", Mask)];
        const COMBINE: &[Input] = &[
            input("first", "First", Mask),
            input("second", "Second", Mask),
        ];
        // Cracks and ridges are those of a layer.
        const PLACE: &[Input] = &[input("layer", "Layer", Layer)];
        match self {
            Self::Output => OUTPUT,
            Self::Blend => BLEND,
            Self::Settle => SETTLE,
            Self::Adjust => ADJUST,
            Self::Combine => COMBINE,
            Self::Place => PLACE,
            Self::Scan | Self::Own | Self::Plain | Self::Noise | Self::Part | Self::Marks => &[],
        }
    }
    /// What it hands on. Nothing takes the output.
    pub fn output(self) -> Option<Wire> {
        match self {
            Self::Output => None,
            Self::Scan | Self::Own | Self::Plain | Self::Blend | Self::Settle | Self::Adjust => {
                Some(Wire::Layer)
            }
            Self::Noise | Self::Place | Self::Part | Self::Marks | Self::Combine => {
                Some(Wire::Mask)
            }
        }
    }
    /// What it does, in a line.
    pub fn about(self) -> &'static str {
        match self {
            Self::Output => "The finished surface.",
            Self::Scan => "Bark or moss from a photo, laid so that it never repeats.",
            Self::Own => "The bark or the leaf that the generator has by itself.",
            Self::Plain => "One colour, smooth or crumbly: soil, paint, bare wood.",
            Self::Blend => "Two layers, of which the higher one is seen.",
            Self::Settle => "Something that lies on another layer from its cracks up: moss, snow.",
            Self::Adjust => "Other colours, depth or shine for a layer.",
            Self::Noise => "Patches by chance.",
            Self::Place => "The foot, cracks, ridges, upper sides or hollows.",
            Self::Part => "The edge, the tip or the middle of a leaf.",
            Self::Marks => "Short lines across the bark, as on cherries and birches.",
            Self::Combine => "Two masks as one.",
        }
    }
    /// What can be set on it.
    pub fn properties(self) -> &'static [Property] {
        match self {
            Self::Output => &[],
            Self::Scan => &SCAN,
            Self::Own => &OWN,
            Self::Plain => &PLAIN,
            Self::Blend => &BLEND,
            Self::Settle => &SETTLE,
            Self::Adjust => &ADJUST,
            Self::Noise => &NOISE,
            Self::Place => &PLACE,
            Self::Part => &PART,
            Self::Marks => &MARKS,
            Self::Combine => &COMBINE,
        }
    }
    fn property(self, key: &str) -> Option<&'static Property> {
        self.properties().iter().find(|p| p.key == key)
    }
}

/// Identifies a node within its material. Never used twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NodeId(pub u32);

/// One step of a material.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    /// Its identity.
    pub id: NodeId,
    /// What it does.
    pub step: Step,
    /// Where its card is in the editor.
    #[serde(default)]
    pub at: [f32; 2],
    /// Where its inputs come from, by their keys.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    inputs: BTreeMap<String, NodeId>,
    /// What differs from the defaults.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    settings: BTreeMap<String, Value>,
}
impl Node {
    /// Where an input comes from.
    pub fn input(&self, key: &str) -> Option<NodeId> {
        self.inputs.get(key).copied()
    }
    /// A number, or 0 if it has none of that name.
    pub fn number(&self, key: &str) -> f32 {
        match (self.settings.get(key), self.step.property(key)) {
            (Some(Value::Number(v)), _) => *v,
            (
                _,
                Some(Property {
                    holds: Holds::Number { default, .. },
                    ..
                }),
            ) => *default,
            _ => 0.,
        }
    }
    /// The name of a choice, or nothing if it has none of that name.
    pub fn choice(&self, key: &str) -> &str {
        match (self.settings.get(key), self.step.property(key)) {
            (Some(Value::Text(v)), _) => v,
            (
                _,
                Some(Property {
                    holds: Holds::Choice(names),
                    ..
                }),
            ) => names[0],
            _ => "",
        }
    }
    /// A colour in sRGB, or black if it has none of that name.
    pub fn color(&self, key: &str) -> [u8; 3] {
        let text = match (self.settings.get(key), self.step.property(key)) {
            (Some(Value::Text(v)), _) => v,
            (
                _,
                Some(Property {
                    holds: Holds::Color(default),
                    ..
                }),
            ) => *default,
            _ => "",
        };
        parse_color(text).unwrap_or_default()
    }
    /// Whether a property has another value than its default.
    pub fn differs(&self, key: &str) -> bool {
        self.settings.contains_key(key)
    }
    /// Puts the default of a property back.
    pub fn reset(&mut self, key: &str) {
        self.settings.remove(key);
    }
    /// Sets a property. Values it cannot have change nothing, and numbers are brought into
    /// their range. The default is as if it was never set.
    pub fn set(&mut self, key: &str, value: Value) {
        let Some(p) = self.step.property(key) else {
            return;
        };
        let value = match (value, p.holds) {
            (Value::Number(v), Holds::Number { range, .. }) if !v.is_nan() => {
                Value::Number(v.clamp(range.0, range.1))
            }
            (value, _) => value,
        };
        let same = match (&value, p.holds) {
            (Value::Number(v), Holds::Number { default, .. }) => *v == default,
            (Value::Text(v), Holds::Choice(names)) => v == names[0],
            (Value::Text(v), Holds::Color(default)) => v.eq_ignore_ascii_case(default),
            _ => false,
        };
        if same {
            self.settings.remove(key);
        } else if fits(&value, p).is_ok() {
            self.settings.insert(key.into(), value);
        }
    }
}
fn fits(value: &Value, p: &Property) -> Result<(), &'static str> {
    let setting = Setting {
        value: Some(value.clone()),
        ..Setting::default()
    };
    setting.check(p)
}

/// Settings of a generator that do nothing while it wears a material.
const REPLACED: &[&str] = &["tint", "color", "second", "second_share", "relief"];

/// More than a material needs, and few enough to paint quickly.
pub const MAX_NODES: usize = 64;

/// Identifies a material within its model.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct MaterialId(pub u32);

/// A surface as nodes and the wires between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    /// Its identity, which [`Model::add_material`](crate::Model::add_material) gives it.
    pub(crate) id: MaterialId,
    /// What people call it.
    pub name: String,
    /// The id for the next node.
    next: u32,
    nodes: Vec<Node>,
}
impl Material {
    /// A scan and the output that shows it.
    pub fn new(name: impl Into<String>) -> Self {
        let mut out = Self {
            id: MaterialId::default(),
            name: name.into(),
            next: 0,
            nodes: Vec::new(),
        };
        let output = out.push(Step::Output);
        let scan = out.push(Step::Scan);
        out.nodes[0].inputs.insert("layer".into(), scan);
        out.nodes[0].at = [260., 0.];
        debug_assert_eq!(output, out.output().id);
        out
    }
    /// What the generator that wears it looks like anyway, to begin with.
    pub fn own(name: impl Into<String>) -> Self {
        let mut out = Self::new(name);
        out.nodes[1].step = Step::Own;
        out
    }
    /// Whether it does what a setting of a generator would do otherwise. Leaves keep the
    /// outline of their texture, and [`Step::Own`] shows it.
    pub fn replaces(&self, kind: Kind, key: &str) -> bool {
        let shown = || kind == Kind::Leaf || self.order().iter().any(|n| n.step == Step::Own);
        REPLACED.contains(&key) || key == "texture" && !shown()
    }
    fn push(&mut self, step: Step) -> NodeId {
        let id = NodeId(self.next);
        self.next += 1;
        self.nodes.push(Node {
            id,
            step,
            at: [0.; 2],
            inputs: BTreeMap::new(),
            settings: BTreeMap::new(),
        });
        id
    }
    /// Its identity in the model.
    pub fn id(&self) -> MaterialId {
        self.id
    }
    /// All nodes.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
    /// The node with this id.
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }
    /// The node with this id, to change its settings.
    pub fn node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }
    /// The one node of kind [`Step::Output`].
    pub fn output(&self) -> &Node {
        let found = self.nodes.iter().find(|n| n.step == Step::Output);
        found.expect("every material has an output")
    }
    /// Adds a node without wires.
    pub fn add(&mut self, step: Step) -> Result<NodeId, ModelError> {
        if step == Step::Output {
            return Err(ModelError::Material("it has an output already"));
        }
        if self.nodes.len() >= MAX_NODES || self.next == u32::MAX {
            return Err(ModelError::Material("it has too many nodes"));
        }
        Ok(self.push(step))
    }
    /// Copies nodes with the wires that lead to them, a bit below the first ones. There is only
    /// one output, so that is left out.
    pub fn duplicate(&mut self, ids: &[NodeId]) -> Result<Vec<NodeId>, ModelError> {
        let nodes = self.nodes.iter();
        let nodes = nodes.filter(|n| n.step != Step::Output && ids.contains(&n.id));
        let nodes: Vec<Node> = nodes.cloned().collect();
        if self.nodes.len() + nodes.len() > MAX_NODES || self.next > u32::MAX - MAX_NODES as u32 {
            return Err(ModelError::Material("it has too many nodes"));
        }
        let copies: BTreeMap<NodeId, NodeId> =
            (nodes.iter().map(|n| n.id).zip((self.next..).map(NodeId))).collect();
        self.next += nodes.len() as u32;
        for mut n in nodes {
            n.id = copies[&n.id];
            n.at = [n.at[0] + 24., n.at[1] + 24.];
            for from in n.inputs.values_mut() {
                *from = copies.get(from).copied().unwrap_or(*from);
            }
            self.nodes.push(n);
        }
        Ok(copies.into_values().collect())
    }
    /// Puts the cards in order: the output at the right, everything to the left of what takes
    /// it, and what runs through the first inputs in one line.
    pub fn arrange(&mut self) {
        const STEP: [f32; 2] = [256., 144.];
        // How far each is from the output, on the longest way. What takes a node comes after
        // it in the order.
        let order: Vec<NodeId> = self.order().iter().map(|n| n.id).collect();
        let mut columns: BTreeMap<NodeId, usize> = BTreeMap::new();
        for id in order.iter().rev() {
            let column = *columns.entry(*id).or_default();
            for from in self.node(*id).into_iter().flat_map(|n| n.inputs.values()) {
                let far = columns.entry(*from).or_default();
                *far = (*far).max(column + 1);
            }
        }
        let last = columns.values().copied().max().unwrap_or(0);
        let mut rows: BTreeMap<NodeId, usize> = BTreeMap::new();
        for column in 0..=last {
            // Beside the highest card that takes it, in the order of the inputs there.
            let mut here: Vec<([usize; 2], NodeId)> = (columns.iter())
                .filter(|(_, c)| **c == column)
                .map(|(id, _)| {
                    let takers = self.nodes.iter().filter_map(|n| {
                        let place = |i: &Input| n.input(i.key) == Some(*id);
                        let input = n.step.inputs().iter().position(place)?;
                        Some([*rows.get(&n.id)?, input])
                    });
                    (takers.min().unwrap_or_default(), *id)
                })
                .collect();
            here.sort_unstable();
            // Wires that pass this column keep their line free.
            let passing: Vec<usize> = (self.nodes.iter())
                .filter(|n| columns.get(&n.id).is_some_and(|c| *c < column))
                .filter(|n| {
                    let first = n.step.inputs().first().and_then(|i| n.input(i.key));
                    first.is_some_and(|from| columns[&from] > column)
                })
                .filter_map(|n| rows.get(&n.id).copied())
                .collect();
            let mut free = 0;
            for ([beside, _], id) in here {
                let mut row = free.max(beside);
                while passing.contains(&row) {
                    row += 1;
                }
                rows.insert(id, row);
                free = row + 1;
            }
        }
        // What leads nowhere waits below.
        let below = rows.values().copied().max().unwrap_or(0) + 1;
        let mut waiting = 0;
        for n in &mut self.nodes {
            let (column, row) = match (columns.get(&n.id), rows.get(&n.id)) {
                (Some(column), Some(row)) => (last - column, *row),
                _ => {
                    waiting += 1;
                    (waiting - 1, below)
                }
            };
            n.at = [column as f32 * STEP[0], row as f32 * STEP[1]];
        }
    }
    /// The same without what cannot be seen on a plant: names, places of cards, and nodes that
    /// lead nowhere.
    pub fn painted(&self) -> Self {
        let mut out = self.clone();
        let seen: Vec<NodeId> = self.order().iter().map(|n| n.id).collect();
        out.nodes.retain(|n| seen.contains(&n.id));
        out.nodes.iter_mut().for_each(|n| n.at = [0.; 2]);
        out.name.clear();
        out.next = seen.iter().map(|id| id.0 + 1).max().unwrap_or(0);
        out
    }
    /// Removes nodes with their wires. The output stays.
    pub fn remove(&mut self, ids: &[NodeId]) {
        self.nodes
            .retain(|n| n.step == Step::Output || !ids.contains(&n.id));
        let left: Vec<NodeId> = self.nodes.iter().map(|n| n.id).collect();
        for n in &mut self.nodes {
            n.inputs.retain(|_, from| left.contains(from));
        }
    }
    /// Leads what `from` hands on into an input, in place of what was there. `None` empties it.
    pub fn connect(
        &mut self,
        to: NodeId,
        key: &str,
        from: Option<NodeId>,
    ) -> Result<(), ModelError> {
        let wrong = |why| Err(ModelError::Material(why));
        let Some(node) = self.node(to) else {
            return wrong("a node is missing");
        };
        let Some(input) = node.step.inputs().iter().find(|i| i.key == key) else {
            return wrong("a node has no such input");
        };
        if let Some(from) = from {
            match self.node(from) {
                None => return wrong("a node is missing"),
                Some(n) if n.step.output() != Some(input.wire) => {
                    return wrong("a layer and a mask do not fit together");
                }
                _ => {}
            }
            if self.needs(from, to) {
                return wrong("its wires lead in a circle");
            }
        }
        let inputs = &mut self.node_mut(to).expect("it was just found").inputs;
        match from {
            Some(from) => inputs.insert(key.into(), from),
            None => inputs.remove(key),
        };
        Ok(())
    }
    /// Whether a node is the other one, or takes something from it around any corners.
    fn needs(&self, id: NodeId, other: NodeId) -> bool {
        let (mut open, mut seen) = (vec![id], vec![id]);
        while let Some(id) = open.pop() {
            if id == other {
                return true;
            }
            for from in self.node(id).into_iter().flat_map(|n| n.inputs.values()) {
                if !seen.contains(from) {
                    seen.push(*from);
                    open.push(*from);
                }
            }
        }
        false
    }
    /// What the output needs, each node after those it takes something from. Others change
    /// nothing. The output is the last one.
    pub fn order(&self) -> Vec<&Node> {
        self.after_inputs(vec![(self.output(), false)])
    }
    /// All nodes, each after those it takes something from. The output is the last one.
    pub fn sorted(&self) -> Vec<&Node> {
        let others = self.nodes.iter().filter(|n| n.step != Step::Output);
        let all = [self.output()].into_iter().chain(others);
        self.after_inputs(all.map(|n| (n, false)).collect())
    }
    /// `open` are nodes, the last one first, and whether their inputs are there.
    fn after_inputs<'a>(&'a self, mut open: Vec<(&'a Node, bool)>) -> Vec<&'a Node> {
        let mut out: Vec<&Node> = Vec::new();
        while let Some((node, ready)) = open.pop() {
            if out.iter().any(|n| n.id == node.id) {
                continue;
            }
            if ready {
                out.push(node);
                continue;
            }
            open.push((node, true));
            let inputs = node.step.inputs().iter().rev();
            let from = inputs.filter_map(|i| self.node(node.input(i.key)?));
            open.extend(from.map(|n| (n, false)));
        }
        out
    }
    /// Checks all of it, as files can come from anyone.
    pub(crate) fn check(&self) -> Result<(), ModelError> {
        let wrong = |why| Err(ModelError::Material(why));
        if self.nodes.len() > MAX_NODES {
            return wrong("it has too many nodes");
        }
        let outputs = self.nodes.iter().filter(|n| n.step == Step::Output);
        if outputs.count() != 1 {
            return wrong("it does not have one output");
        }
        for (i, n) in self.nodes.iter().enumerate() {
            if n.id.0 >= self.next || self.nodes[..i].iter().any(|other| other.id == n.id) {
                return wrong("an id is out of order");
            }
            if !n.at.iter().all(|v| v.abs() < 1e7) {
                return wrong("a card is out of reach");
            }
            for (key, from) in &n.inputs {
                let Some(input) = n.step.inputs().iter().find(|i| i.key == key) else {
                    return wrong("a node has no such input");
                };
                match self.node(*from) {
                    None => return wrong("a node is missing"),
                    Some(f) if f.step.output() != Some(input.wire) => {
                        return wrong("a layer and a mask do not fit together");
                    }
                    Some(f) if self.needs(f.id, n.id) => {
                        return wrong("its wires lead in a circle");
                    }
                    _ => {}
                }
            }
            for (key, value) in &n.settings {
                let wrong = |why| {
                    let name = format!("{}: {}", self.name, n.step.name());
                    Err(ModelError::Setting(name, key.clone(), why))
                };
                match n.step.property(key) {
                    None => return wrong("is not known"),
                    Some(p) => fits(value, p).or_else(wrong)?,
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bark with moss in its cracks.
    fn mossy() -> (Material, [NodeId; 4]) {
        let mut m = Material::new("Mossy");
        let bark = m.nodes()[1].id;
        let [moss, cracks, settle] =
            [Step::Plain, Step::Place, Step::Settle].map(|s| m.add(s).unwrap());
        m.node_mut(cracks)
            .unwrap()
            .set("where", Value::Text("cracks".into()));
        for (to, key, from) in [
            (cracks, "layer", bark),
            (settle, "on", bark),
            (settle, "top", moss),
            (settle, "mask", cracks),
            (m.output().id, "layer", settle),
        ] {
            m.connect(to, key, Some(from)).unwrap();
        }
        (m, [bark, moss, cracks, settle])
    }

    #[test]
    fn what_a_node_needs_comes_before_it() {
        let (mut m, [bark, moss, cracks, settle]) = mossy();
        m.add(Step::Noise).unwrap();
        let order: Vec<NodeId> = m.order().iter().map(|n| n.id).collect();
        assert_eq!(order.len(), 5, "what nobody needs is left out");
        let at = |id| order.iter().position(|o| *o == id).unwrap();
        assert!(at(bark) < at(cracks) && at(cracks) < at(settle) && at(moss) < at(settle));
        assert_eq!(order.last(), Some(&m.output().id));
    }

    #[test]
    fn only_what_fits_is_connected() {
        let (mut m, [bark, _, cracks, settle]) = mossy();
        let before = m.clone();
        let output = m.output().id;
        assert!(m.connect(output, "layer", Some(cracks)).is_err(), "a mask");
        assert!(
            m.connect(cracks, "layer", Some(settle)).is_err(),
            "a circle"
        );
        assert!(m.connect(settle, "on", Some(settle)).is_err(), "itself");
        assert!(m.connect(settle, "side", Some(bark)).is_err());
        assert!(m.connect(settle, "on", Some(output)).is_err());
        assert!(m.add(Step::Output).is_err());
        assert_eq!(m, before);
        m.remove(&[bark, output]);
        assert_eq!(m.node(settle).unwrap().input("on"), None);
        assert_eq!(m.output().id, output);
        m.check().unwrap();
    }

    #[test]
    fn copies_keep_their_wires() {
        let (mut m, [bark, moss, cracks, settle]) = mossy();
        let output = m.output().id;
        let new = m.duplicate(&[bark, cracks, settle, output]).unwrap();
        assert_eq!(new.len(), 3, "one output is enough");
        let copy = m.node(new[2]).unwrap();
        assert_eq!(copy.input("on"), Some(new[0]));
        assert_eq!(copy.input("mask"), Some(new[1]));
        assert_eq!(copy.input("top"), Some(moss), "from outside");
        m.check().unwrap();
        // They lead nowhere, so nothing else is painted.
        assert_eq!(m.painted(), mossy().0.painted());
        m.painted().check().unwrap();
        while m.duplicate(&[bark, moss, cracks]).is_ok() {}
        assert!(m.nodes().len() <= MAX_NODES);
    }

    #[test]
    fn cards_stand_in_order() {
        let (mut m, _) = mossy();
        m.add(Step::Noise).unwrap();
        m.arrange();
        for (i, n) in m.nodes().iter().enumerate() {
            assert!(m.nodes()[..i].iter().all(|o| o.at != n.at), "{:?}", n.step);
            for from in n.inputs.values() {
                assert!(m.node(*from).unwrap().at[0] < n.at[0]);
            }
        }
        m.check().unwrap();
    }

    #[test]
    fn settings_stay_in_their_range() {
        let (mut m, [bark, ..]) = mossy();
        let n = m.node_mut(bark).unwrap();
        n.set("size", Value::Number(1e9));
        n.set("depth", Value::Number(f32::NAN));
        n.set("scan", Value::Text("granite".into()));
        n.set("color", Value::Text("red".into()));
        assert_eq!((n.number("size"), n.number("depth")), (10., 1.));
        assert_eq!(n.choice("scan"), SCANS[0]);
        assert_eq!(n.color("color"), [0x6e, 0x57, 0x41]);
        n.set("size", Value::Number(1.));
        assert!(n.settings.is_empty(), "a default is not written");
    }

    #[test]
    fn files_come_back_and_bad_ones_are_refused() {
        let (m, _) = mossy();
        let text = serde_json::to_string(&m).unwrap();
        let read = |text: &str| {
            let m: Material = serde_json::from_str(text).map_err(|_| ())?;
            m.check().map(|()| m).map_err(|_| ())
        };
        assert_eq!(read(&text), Ok(m));
        for (from, to) in [
            (r#""layer":4"#, r#""layer":0"#),
            (r#""layer":4"#, r#""layer":77"#),
            (r#""layer":4"#, r#""layer":3"#),
            (r#""layer":1"#, r#""layer":4"#),
            (r#""step":"plain""#, r#""step":"output""#),
            (r#""where":"cracks""#, r#""where":"moon""#),
            (r#""where":"cracks""#, r#""where":3"#),
            (r#""next":5"#, r#""next":2"#),
        ] {
            assert!(text.contains(from), "{from} in {text}");
            assert!(read(&text.replace(from, to)).is_err(), "{from} to {to}");
        }
    }

    #[test]
    fn the_tables_are_sound() {
        for step in Step::ALL {
            for p in step.properties() {
                let value = match p.holds {
                    Holds::Number { default, .. } => Value::Number(default),
                    Holds::Choice(names) => Value::Text(names[0].into()),
                    Holds::Color(text) => Value::Text(text.into()),
                };
                assert_eq!(fits(&value, p), Ok(()), "{} of {}", p.key, step.name());
                assert!(p.about.ends_with('.'), "{} of {}", p.key, step.name());
            }
        }
        for name in SCANS {
            assert!(tree_texture::find(name).is_some(), "{name}");
        }
    }
}
