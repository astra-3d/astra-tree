use crate::material::{Material, MaterialId};
use crate::properties::{Holds, Property, parse_color, properties, property};
use crate::{Curve, Life, Limb, MAX_PICTURES, Picture, Shared, Stamp, Touch};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use tree_texture::Photo;

/// What a generator makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// The ground that everything grows from. A model has exactly one.
    Tree,
    /// Trunks, boughs, twigs and roots.
    Branch,
    /// Stems that climb around a branch.
    Vine,
    /// Blades along a branch: grass, palm fronds, banana leaves.
    Frond,
    /// Leaves, needles and petals.
    Leaf,
    /// Rounded masses: leaf clouds, fruit, buds.
    Blob,
    /// One closed shape around a branch and all that grows on it: chunky crowns.
    Canopy,
    /// Broken, sawn and hollow ends of branches.
    Cap,
    /// Burls, scars and hollows in bark.
    Knot,
    /// Moss, snow and lichen on bark.
    Shell,
    /// Shelf mushrooms and peeling bark.
    Fin,
    /// Areas that others are scattered on.
    Zone,
    /// The parts of another generator once more, on another parent.
    Reference,
    /// Meshes from files: acorns, stones, flowers.
    Mesh,
}
impl Kind {
    /// Whether its parts can be put on certain places.
    pub fn is_stamped(self) -> bool {
        matches!(self, Self::Branch | Self::Knot | Self::Fin)
    }
    /// Every kind.
    pub const ALL: [Self; 14] = [
        Self::Tree,
        Self::Branch,
        Self::Vine,
        Self::Frond,
        Self::Leaf,
        Self::Blob,
        Self::Canopy,
        Self::Cap,
        Self::Knot,
        Self::Shell,
        Self::Fin,
        Self::Zone,
        Self::Reference,
        Self::Mesh,
    ];
    /// Whether it can have a [`Material`].
    pub fn wears(self) -> bool {
        matches!(self, Self::Branch | Self::Leaf)
    }
    /// Whether this can grow on a generator of kind `parent`.
    pub fn grows_on(self, parent: Self) -> bool {
        match self {
            Self::Tree => false,
            Self::Branch | Self::Blob | Self::Reference | Self::Mesh => parent.is_ground(),
            Self::Zone => parent == Self::Tree || parent.carries(),
            Self::Leaf => parent == Self::Zone || parent.carries(),
            Self::Vine | Self::Cap => parent == Self::Branch,
            Self::Frond | Self::Canopy | Self::Knot | Self::Shell | Self::Fin => parent.carries(),
        }
    }
    /// Whether anything can grow on it.
    pub fn is_ground(self) -> bool {
        matches!(self, Self::Tree | Self::Zone) || self.carries()
    }
    /// Whether it makes stems, on which other parts can grow.
    pub fn carries(self) -> bool {
        matches!(self, Self::Branch | Self::Vine)
    }
    /// Whether its parts sit on the bark of their parent and follow it.
    pub fn sits_on_bark(self) -> bool {
        matches!(self, Self::Cap | Self::Knot | Self::Shell | Self::Fin)
    }
    /// Its name in the editor.
    pub fn name(self) -> &'static str {
        match self {
            Self::Tree => "Tree",
            Self::Branch => "Branch",
            Self::Vine => "Vine",
            Self::Frond => "Frond",
            Self::Leaf => "Leaf",
            Self::Blob => "Blob",
            Self::Canopy => "Canopy",
            Self::Cap => "Cap",
            Self::Knot => "Knot",
            Self::Shell => "Shell",
            Self::Fin => "Fin",
            Self::Zone => "Zone",
            Self::Reference => "Reference",
            Self::Mesh => "Mesh",
        }
    }
}

/// Identifies a generator within its model. Never used twice.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Default,
)]
#[serde(transparent)]
pub struct GeneratorId(pub u32);

/// The main value of a setting.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    /// For [`Holds::Number`].
    Number(f32),
    /// For [`Holds::Choice`] and [`Holds::Color`].
    Text(String),
}

/// What someone changed about a property. What is `None` keeps its default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    /// The value itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    /// How much parts differ, as a share of the value from 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variance: Option<f32>,
    /// A factor by the place on the parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub across: Option<Curve>,
    /// A factor by the distance from the base.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub along: Option<Curve>,
}
impl Setting {
    /// Whether it says nothing.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
    pub(crate) fn check(&self, p: &Property) -> Result<(), &'static str> {
        match (&self.value, p.holds) {
            (None, _) => {}
            (Some(Value::Number(v)), Holds::Number { range, .. }) => {
                if !(range.0..=range.1).contains(v) {
                    return Err("is out of its range");
                }
            }
            (Some(Value::Text(name)), Holds::Choice(names)) => {
                if !names.contains(&name.as_str()) {
                    return Err("has a choice that does not exist");
                }
            }
            (Some(Value::Text(text)), Holds::Color(_)) => {
                if parse_color(text).is_none() {
                    return Err("has a colour that is not written #rrggbb");
                }
            }
            _ => return Err("has a value of the wrong type"),
        }
        match self.variance {
            Some(_) if !p.varies => return Err("does not vary"),
            Some(v) if !(0. ..=1.).contains(&v) => return Err("has a variance outside 0 to 1"),
            _ => {}
        }
        if self.across.is_some() && !p.across || self.along.is_some() && p.along.is_none() {
            return Err("has a curve it cannot have");
        }
        Ok(())
    }
}

/// A rule that makes parts of a plant: one trunk, all twigs, all leaves.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generator {
    /// Its identity.
    pub id: GeneratorId,
    /// What it makes.
    pub kind: Kind,
    /// What people call it.
    pub name: String,
    /// What its parts grow on. Only the tree has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<GeneratorId>,
    /// For a [`Kind::Reference`], whose parts it repeats, with everything on them.
    /// [`Model::refer`] changes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<GeneratorId>,
    /// For a [`Kind::Mesh`], what its parts look like.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<Shared>,
    /// What it shows where `texture` is `own`. Bark for branches, a leaf for leaves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<Picture>,
    /// For a [`Kind::Branch`], limbs that were drawn. If there are any, they take the place of
    /// those that would grow by chance.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drawn: Vec<Limb>,
    /// Where parts differ from what the settings say, in the order in which it was brushed.
    /// Kinds that grow once on every parent have none of it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub brushed: Vec<Touch>,
    /// Parts that were put on certain places, beside those that grow by chance. Only for a
    /// [`Kind::Branch`], [`Kind::Knot`] or [`Kind::Fin`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stamped: Vec<Stamp>,
    /// For branches and leaves, the surface that they wear in place of their texture. Leaves
    /// that are drawn have no picture to paint, and look as without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<MaterialId>,
    /// Another seed makes other parts in the same style.
    #[serde(default)]
    pub seed: u32,
    /// Leaves out its parts and everything on them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Where its card is in the editor.
    #[serde(default)]
    pub at: [f32; 2],
    /// What differs from the defaults, by the key of the property.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, Setting>,
}
impl Generator {
    /// The number of a property, or 0 if it has none.
    pub fn number(&self, key: &str) -> f32 {
        if let Some(Value::Number(v)) = self.settings.get(key).and_then(|s| s.value.as_ref()) {
            return *v;
        }
        match property(self.kind, key).map(|p| p.holds) {
            Some(Holds::Number { default, .. }) => default,
            _ => 0.,
        }
    }
    /// The name of the choice that was made, or nothing if the property has none.
    pub fn choice(&self, key: &str) -> &str {
        if let Some(Value::Text(v)) = self.settings.get(key).and_then(|s| s.value.as_ref()) {
            return v;
        }
        match property(self.kind, key).map(|p| p.holds) {
            Some(Holds::Choice(names)) => names[0],
            _ => "",
        }
    }
    /// The texture that was chosen, if there is one.
    pub fn texture(&self) -> Option<Photo> {
        match self.choice("texture") {
            "own" => self.picture.as_ref()?.photo().ok(),
            name => tree_texture::find(name),
        }
    }
    /// Whether a material would be seen on it. Leaves that are drawn have no picture.
    pub fn can_wear(&self) -> bool {
        self.kind.wears() && (self.kind != Kind::Leaf || self.texture().is_some())
    }
    /// Whether it can have a picture of its own, and whether that is one of a leaf.
    pub fn takes_picture(&self) -> Option<bool> {
        property(self.kind, "texture").map(|_| self.kind == Kind::Leaf)
    }
    /// A colour in sRGB, or black if the property has none.
    pub fn color(&self, key: &str) -> [u8; 3] {
        let own = match self.settings.get(key).and_then(|s| s.value.as_ref()) {
            Some(Value::Text(text)) => parse_color(text),
            _ => None,
        };
        let default = || match property(self.kind, key)?.holds {
            Holds::Color(text) => parse_color(text),
            _ => None,
        };
        own.or_else(default).unwrap_or_default()
    }
    /// How much parts differ in a property, from 0 to 1.
    pub fn variance(&self, key: &str) -> f32 {
        self.settings
            .get(key)
            .and_then(|s| s.variance)
            .unwrap_or(0.)
    }
    /// The curve over the place on the parent, unless it is 1 everywhere.
    pub fn across(&self, key: &str) -> Option<&Curve> {
        self.settings.get(key)?.across.as_ref()
    }
    /// The curve from base to tip.
    pub fn along(&self, key: &str) -> Curve {
        let own = self.settings.get(key).and_then(|s| s.along.clone());
        let default = || property(self.kind, key)?.along.and_then(Curve::new);
        own.or_else(default).unwrap_or_else(|| Curve::flat(1.))
    }
    /// Changes a setting. Afterwards it is as if values equal to the default, and those that
    /// the property cannot have, were never set. Numbers are brought into their range.
    pub fn change(&mut self, key: &str, change: impl FnOnce(&mut Setting)) {
        let Some(p) = property(self.kind, key) else {
            return;
        };
        let mut setting = self.settings.remove(key).unwrap_or_default();
        change(&mut setting);
        if let (Some(Value::Number(v)), Holds::Number { default, range, .. }) =
            (&mut setting.value, p.holds)
        {
            *v = if v.is_nan() {
                default
            } else {
                v.clamp(range.0, range.1)
            };
        }
        let same = match (&setting.value, p.holds) {
            (Some(Value::Number(v)), Holds::Number { default, .. }) => *v == default,
            (Some(Value::Text(v)), Holds::Choice(names)) => v == names[0],
            (Some(Value::Text(v)), Holds::Color(default)) => v.eq_ignore_ascii_case(default),
            _ => false,
        };
        if same {
            setting.value = None;
        }
        setting.variance = setting.variance.filter(|v| *v > 0.).map(|v| v.min(1.));
        let flat = Curve::flat(1.);
        setting.across = setting.across.filter(|c| *c != flat);
        setting.along = setting
            .along
            .filter(|c| p.along.is_none_or(|default| c.points() != default));
        if setting.check(p).is_ok() && !setting.is_empty() {
            self.settings.insert(key.into(), setting);
        }
    }
    /// Sets a number.
    pub fn set_number(&mut self, key: &str, value: f32) {
        self.change(key, |s| s.value = Some(Value::Number(value)));
    }
    /// Makes a choice, or sets a colour.
    pub fn set_choice(&mut self, key: &str, name: &str) {
        self.change(key, |s| s.value = Some(Value::Text(name.into())));
    }
}

/// A plant as a set of rules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    /// The version of the format, see [`Model::VERSION`].
    format: u32,
    /// What people call it.
    pub name: String,
    /// Another seed makes another plant of the same kind.
    #[serde(default)]
    pub seed: u32,
    /// Its age, its health and the season it is seen in.
    #[serde(default, skip_serializing_if = "is_normal")]
    pub life: Life,
    /// The id for the next generator.
    next: u32,
    /// Parents come before their children.
    generators: Vec<Generator>,
    /// Surfaces that people made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    materials: Vec<Material>,
}

fn is_normal(life: &Life) -> bool {
    *life == Life::default()
}

/// More than a model for people needs, and few enough to handle quickly.
pub const MAX_GENERATORS: usize = 512;

/// Each is painted anew when it changes.
pub const MAX_MATERIALS: usize = 32;

/// Why a model was not read or changed.
#[derive(Clone, Debug, PartialEq)]
pub enum ModelError {
    /// It is not a model, or damaged. With what the reader says.
    Unreadable(String),
    /// It was written by a newer version of Astra Tree.
    TooNew(u32),
    /// Generators do not form one tree.
    Hierarchy(&'static str),
    /// A material is not one that can be painted.
    Material(&'static str),
    /// A setting of this generator is wrong.
    Setting(String, String, &'static str),
}
impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(why) => write!(f, "this is not an Astra Tree model: {why}"),
            Self::TooNew(version) => write!(
                f,
                "this model was made by a newer Astra Tree (format {version}, this one reads up to {})",
                Model::VERSION
            ),
            Self::Hierarchy(why) => write!(f, "the generators do not fit together: {why}"),
            Self::Material(why) => write!(f, "a material cannot be used: {why}"),
            Self::Setting(name, key, why) => write!(f, "\"{key}\" of \"{name}\" {why}"),
        }
    }
}
impl std::error::Error for ModelError {}

impl Model {
    /// The format that is written. Older ones can be read.
    pub const VERSION: u32 = 1;

    /// Bare ground.
    pub fn new(name: impl Into<String>) -> Self {
        let tree = Generator {
            id: GeneratorId(0),
            kind: Kind::Tree,
            name: "Tree".into(),
            parent: None,
            target: None,
            form: None,
            picture: None,
            drawn: Vec::new(),
            brushed: Vec::new(),
            stamped: Vec::new(),
            material: None,
            seed: 0,
            hidden: false,
            at: [0.; 2],
            settings: BTreeMap::new(),
        };
        Self {
            format: Self::VERSION,
            name: name.into(),
            seed: 1,
            life: Life::default(),
            next: 1,
            generators: vec![tree],
            materials: Vec::new(),
        }
    }
    /// The one generator of kind [`Kind::Tree`].
    pub fn root(&self) -> GeneratorId {
        self.generators[0].id
    }
    /// All generators, parents before their children.
    pub fn generators(&self) -> &[Generator] {
        &self.generators
    }
    /// The generator with this id.
    pub fn generator(&self, id: GeneratorId) -> Option<&Generator> {
        self.generators.iter().find(|g| g.id == id)
    }
    /// The generator with this id, to change it. Its place in the hierarchy is changed with
    /// [`Model::move_to`] only; another `id`, `kind`, `parent` or `target` set here breaks the model.
    pub fn generator_mut(&mut self, id: GeneratorId) -> Option<&mut Generator> {
        self.generators.iter_mut().find(|g| g.id == id)
    }
    /// Lets something new grow on `parent`.
    pub fn add(
        &mut self,
        kind: Kind,
        name: impl Into<String>,
        parent: GeneratorId,
    ) -> Result<GeneratorId, ModelError> {
        let on = self
            .generator(parent)
            .ok_or(ModelError::Hierarchy("there is no such parent"))?;
        if !kind.grows_on(on.kind) {
            return Err(ModelError::Hierarchy("this does not grow on that parent"));
        }
        if self.generators.len() >= MAX_GENERATORS {
            return Err(ModelError::Hierarchy("there are too many"));
        }
        let siblings = self.generators.iter().filter(|g| g.parent == Some(parent));
        let at = [on.at[0] + 220., on.at[1] + 110. * siblings.count() as f32];
        let id = GeneratorId(self.next);
        self.next += 1;
        self.generators.push(Generator {
            id,
            kind,
            name: name.into(),
            parent: Some(parent),
            target: None,
            form: None,
            picture: None,
            drawn: Vec::new(),
            brushed: Vec::new(),
            stamped: Vec::new(),
            material: None,
            seed: id.0,
            hidden: false,
            at,
            settings: BTreeMap::new(),
        });
        Ok(id)
    }
    /// Whether `id` is `above` or grows on it, directly or not.
    pub fn is_within(&self, id: GeneratorId, above: GeneratorId) -> bool {
        let mut next = Some(id);
        while let Some(id) = next {
            if id == above {
                return true;
            }
            next = self.generator(id).and_then(|g| g.parent);
        }
        false
    }
    /// Lets a generator, with everything on it, grow on another parent.
    pub fn move_to(&mut self, id: GeneratorId, parent: GeneratorId) -> Result<(), ModelError> {
        let (Some(moved), Some(on)) = (self.generator(id), self.generator(parent)) else {
            return Err(ModelError::Hierarchy("there is no such generator"));
        };
        if !moved.kind.grows_on(on.kind) {
            return Err(ModelError::Hierarchy("this does not grow on that parent"));
        }
        if self.is_within(parent, id) {
            return Err(ModelError::Hierarchy("a part cannot grow on itself"));
        }
        let before = self.generators.clone();
        if let Some(moved) = self.generator_mut(id) {
            moved.parent = Some(parent);
        }
        self.sort();
        self.check_references()
            .inspect_err(|_| self.generators = before)
    }
    /// Lets a reference repeat another generator, or nothing.
    pub fn refer(&mut self, id: GeneratorId, to: Option<GeneratorId>) -> Result<(), ModelError> {
        let Some(reference) = self.generator_mut(id) else {
            return Err(ModelError::Hierarchy("there is no such generator"));
        };
        let before = std::mem::replace(&mut reference.target, to);
        self.check_references().inspect_err(|_| {
            if let Some(reference) = self.generator_mut(id) {
                reference.target = before;
            }
        })
    }
    /// Whether references lead to something that can grow where they are, and never back to
    /// themselves.
    fn check_references(&self) -> Result<(), ModelError> {
        let wrong = |why| Err(ModelError::Hierarchy(why));
        let places: BTreeMap<_, _> = (self.generators.iter().enumerate())
            .map(|(i, g)| (g.id, i))
            .collect();
        let find = |id: GeneratorId| places.get(&id).copied();
        // Growing goes from parents to children and from references to what they repeat. That
        // ends if everything can be put in an order in which all of these ways lead forwards.
        let mut ways: Vec<Vec<usize>> = vec![Vec::new(); self.generators.len()];
        let mut before = vec![0; self.generators.len()];
        for (i, g) in self.generators.iter().enumerate() {
            let parent = g.parent.and_then(find);
            if let Some(parent) = parent {
                ways[parent].push(i);
                before[i] += 1;
            }
            let Some(target) = g.target else { continue };
            if g.kind != Kind::Reference {
                return wrong("something that is no reference repeats others");
            }
            let Some(target) = find(target) else {
                return wrong("a reference repeats something that is missing");
            };
            let kind = self.generators[target].kind;
            if kind == Kind::Reference {
                return wrong("a reference cannot repeat a reference");
            }
            if !parent.is_some_and(|p| kind.grows_on(self.generators[p].kind)) {
                return wrong("what a reference repeats does not grow on its parent");
            }
            ways[i].push(target);
            before[target] += 1;
        }
        let mut ready: Vec<usize> = (0..before.len()).filter(|&i| before[i] == 0).collect();
        let mut done = 0;
        while let Some(i) = ready.pop() {
            done += 1;
            for &next in &ways[i] {
                before[next] -= 1;
                if before[next] == 0 {
                    ready.push(next);
                }
            }
        }
        if done < self.generators.len() {
            return wrong("a reference cannot repeat what it grows on");
        }
        Ok(())
    }
    /// Removes generators with everything that grows on them. The tree always stays.
    pub fn remove(&mut self, ids: &[GeneratorId]) {
        let root = self.root();
        let gone: BTreeSet<_> = (self.generators.iter().map(|g| g.id))
            .filter(|&id| {
                ids.iter()
                    .any(|&above| above != root && self.is_within(id, above))
            })
            .collect();
        self.generators.retain(|g| !gone.contains(&g.id));
        for g in &mut self.generators {
            g.target = g.target.filter(|t| !gone.contains(t));
        }
    }
    /// Copies a generator with everything on it, beside the original.
    pub fn duplicate(&mut self, id: GeneratorId) -> Result<GeneratorId, ModelError> {
        if id == self.root() {
            return Err(ModelError::Hierarchy("there is only one tree"));
        }
        let copies: Vec<Generator> = (self.generators.iter())
            .filter(|g| self.is_within(g.id, id))
            .cloned()
            .collect();
        if copies.is_empty() {
            return Err(ModelError::Hierarchy("there is no such generator"));
        }
        if self.generators.len() + copies.len() > MAX_GENERATORS {
            return Err(ModelError::Hierarchy("there are too many"));
        }
        let mut names = BTreeMap::new();
        for mut copy in copies {
            let new = GeneratorId(self.next);
            self.next += 1;
            names.insert(copy.id, new);
            copy.id = new;
            copy.parent = copy.parent.map(|p| *names.get(&p).unwrap_or(&p));
            copy.at[1] += 120.;
            self.generators.push(copy);
        }
        // References within the copy repeat what is in it.
        for g in &mut self.generators {
            if names.values().any(|&new| new == g.id) {
                g.target = g.target.map(|t| *names.get(&t).unwrap_or(&t));
            }
        }
        Ok(names[&id])
    }
    /// Puts parents before their children and keeps the order otherwise.
    fn sort(&mut self) {
        let mut rest = std::mem::take(&mut self.generators);
        let mut placed = BTreeSet::new();
        while !rest.is_empty() {
            let before = rest.len();
            let mut waiting = Vec::new();
            for g in rest {
                if g.parent.is_none_or(|p| placed.contains(&p)) {
                    placed.insert(g.id);
                    self.generators.push(g);
                } else {
                    waiting.push(g);
                }
            }
            rest = waiting;
            if rest.len() == before {
                // A circle. `check` reports it, as these are not after their parents.
                self.generators.append(&mut rest);
            }
        }
    }
    /// The surfaces that people made.
    pub fn materials(&self) -> &[Material] {
        &self.materials
    }
    /// The material with this id.
    pub fn material(&self, id: MaterialId) -> Option<&Material> {
        self.materials.iter().find(|m| m.id == id)
    }
    /// The material with this id, to change it.
    pub fn material_mut(&mut self, id: MaterialId) -> Option<&mut Material> {
        self.materials.iter_mut().find(|m| m.id == id)
    }
    /// Keeps a material, for generators to wear.
    pub fn add_material(&mut self, mut material: Material) -> Result<MaterialId, ModelError> {
        let last = self.materials.iter().map(|m| m.id.0).max();
        let id = last.map_or(Some(1), |id| id.checked_add(1));
        let Some(id) = id.filter(|_| self.materials.len() < MAX_MATERIALS) else {
            return Err(ModelError::Material("there are too many"));
        };
        material.id = MaterialId(id);
        self.materials.push(material);
        Ok(MaterialId(id))
    }
    /// Removes a material. What wore it shows its texture again.
    pub fn remove_material(&mut self, id: MaterialId) {
        self.materials.retain(|m| m.id != id);
        for g in &mut self.generators {
            g.material = g.material.filter(|m| *m != id);
        }
    }
    /// All different pictures in it.
    pub fn pictures(&self) -> Vec<&Picture> {
        let mut out: Vec<&Picture> = Vec::new();
        for picture in self.generators.iter().filter_map(|g| g.picture.as_ref()) {
            if !out.iter().any(|p| p.is(picture)) {
                out.push(picture);
            }
        }
        out
    }
    /// Files repeat a picture for every generator that has it. In memory it is there once.
    fn share(&mut self) {
        let mut all: Vec<Picture> = Vec::new();
        for picture in self
            .generators
            .iter_mut()
            .filter_map(|g| g.picture.as_mut())
        {
            match all.iter().find(|p| *p == picture) {
                Some(same) => *picture = same.clone(),
                None => all.push(picture.clone()),
            }
        }
    }
    /// The file format: JSON with only what differs from the defaults.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a model has only names and finite numbers")
    }
    /// Reads a model and checks all of it, as files can come from anyone.
    pub fn from_json(text: &str) -> Result<Self, ModelError> {
        #[derive(Deserialize)]
        struct Version {
            format: u32,
        }
        let unreadable = |e: serde_json::Error| ModelError::Unreadable(e.to_string());
        // Files of a newer format may not even parse, so this comes first.
        let Version { format } = serde_json::from_str(text).map_err(unreadable)?;
        if format > Self::VERSION {
            return Err(ModelError::TooNew(format));
        }
        let mut model: Self = serde_json::from_str(text).map_err(unreadable)?;
        if model.generators.len() > MAX_GENERATORS {
            return Err(ModelError::Hierarchy("there are too many"));
        }
        model.share();
        model.sort();
        model.check()?;
        Ok(model)
    }
    fn check(&self) -> Result<(), ModelError> {
        let wrong = |why| Err(ModelError::Hierarchy(why));
        if self.generators.first().is_none_or(|g| g.kind != Kind::Tree) {
            return wrong("it does not start with a tree");
        }
        if !self.life.is_sound() {
            return wrong("its age, health or snow is out of range");
        }
        let mut seen = BTreeMap::new();
        if self.pictures().len() > MAX_PICTURES {
            return wrong("there are too many pictures");
        }
        for g in &self.generators {
            if g.id.0 >= self.next || self.next == u32::MAX {
                return wrong("an id is out of order");
            }
            match (g.kind, g.parent) {
                (Kind::Tree, None) if seen.is_empty() => {}
                (Kind::Tree, _) => return wrong("there is more than one tree"),
                (_, None) => return wrong("a part grows on nothing"),
                (kind, Some(parent)) => match seen.get(&parent) {
                    None => return wrong("a part grows on something that is missing"),
                    Some(&on) if !kind.grows_on(on) => {
                        return wrong("a part grows where it cannot");
                    }
                    _ => {}
                },
            }
            if seen.insert(g.id, g.kind).is_some() {
                return wrong("two have the same id");
            }
            if g.form.is_some() && g.kind != Kind::Mesh {
                return wrong("something else has a mesh of its own");
            }
            if g.material
                .is_some_and(|id| !g.kind.wears() || self.material(id).is_none())
            {
                return wrong("a material is missing, or on something that wears none");
            }
            if !g.drawn.is_empty() && g.kind != Kind::Branch {
                return wrong("something else has drawn limbs");
            }
            Limb::check(&g.drawn).or_else(wrong)?;
            Touch::check(&g.brushed).or_else(wrong)?;
            if !g.stamped.is_empty() && !g.kind.is_stamped() {
                return wrong("something else has stamps");
            }
            Stamp::check(&g.stamped).or_else(wrong)?;
            if let Some(picture) = &g.picture
                && (g.takes_picture() != Some(picture.is_leaf()) || picture.photo().is_err())
            {
                return wrong("a picture in it is damaged");
            }
            if !g.at.iter().all(|v| v.abs() < 1e7) {
                return wrong("a card is out of reach");
            }
            for (key, setting) in &g.settings {
                let wrong = |why| Err(ModelError::Setting(g.name.clone(), key.clone(), why));
                match properties(g.kind).find(|p| p.key == key) {
                    None => return wrong("is not known"),
                    Some(p) => setting.check(p).or_else(wrong)?,
                }
            }
        }
        if self.materials.len() > MAX_MATERIALS {
            return wrong("there are too many materials");
        }
        let same = |i: usize, m: &Material| self.materials[..i].iter().any(|o| o.id == m.id);
        if self.materials.iter().enumerate().any(|(i, m)| same(i, m)) {
            return wrong("two materials have the same id");
        }
        self.materials.iter().try_for_each(Material::check)?;
        self.check_references()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A reference that leads to itself would grow for ever.
    #[test]
    fn references_never_lead_in_a_circle() {
        let (mut m, [trunk, twig, leaf]) = sample();
        let other = m.add(Kind::Branch, "Other", m.root()).unwrap();
        let on_other = m.add(Kind::Reference, "", other).unwrap();
        let on_twig = m.add(Kind::Reference, "", twig).unwrap();
        assert!(m.refer(on_twig, Some(trunk)).is_err(), "it grows on this");
        assert!(m.refer(on_twig, Some(m.root())).is_err());
        assert!(m.refer(on_twig, Some(on_other)).is_err());
        assert!(m.refer(leaf, Some(other)).is_err(), "no reference");
        m.refer(on_other, Some(twig)).unwrap();
        assert!(m.refer(on_twig, Some(other)).is_err(), "around two corners");
        assert_eq!(m.generator(on_twig).unwrap().target, None);
        m.refer(on_twig, Some(leaf)).unwrap();
        // Moving must not close a circle either, and leaves everything as it was.
        let before = m.clone();
        assert!(m.move_to(on_other, twig).is_err());
        assert_eq!(m, before);
        assert_eq!(Model::from_json(&m.to_json()).unwrap(), m);
        // A copy repeats what was copied with it.
        let copy = m.duplicate(twig).unwrap();
        let inside = |g: &&Generator| g.kind == Kind::Reference && g.parent == Some(copy);
        let target = m.generators().iter().find(inside).unwrap().target.unwrap();
        assert!(target != leaf && m.is_within(target, copy));
        m.remove(&[twig]);
        assert_eq!(m.generator(on_other).unwrap().target, None);
        let text = m.to_json().replace(
            "\"kind\": \"reference\"",
            "\"kind\": \"reference\", \"target\": 99",
        );
        assert!(Model::from_json(&text).is_err());
    }

    #[test]
    fn materials_are_worn_and_taken_off() {
        let (mut m, [trunk, _, leaf]) = sample();
        let a = m.add_material(Material::new("A")).unwrap();
        let b = m.add_material(Material::new("B")).unwrap();
        assert_ne!(a, b);
        m.generator_mut(trunk).unwrap().material = Some(b);
        m.generator_mut(leaf).unwrap().material = Some(a);
        assert_eq!(Model::from_json(&m.to_json()).unwrap(), m);
        let mut bad = m.clone();
        bad.generator_mut(bad.root()).unwrap().material = Some(a);
        assert!(
            Model::from_json(&bad.to_json()).is_err(),
            "the ground has none"
        );
        let mut bad = m.clone();
        bad.materials[0].id = b;
        assert!(Model::from_json(&bad.to_json()).is_err(), "the same id");
        m.remove_material(b);
        assert_eq!(m.generator(trunk).unwrap().material, None);
        m.generator_mut(trunk).unwrap().material = Some(b);
        assert!(Model::from_json(&m.to_json()).is_err(), "it is missing");
        while m.add_material(Material::new("")).is_ok() {}
        assert_eq!(m.materials().len(), MAX_MATERIALS);
    }

    #[test]
    fn drawn_limbs_are_kept_and_checked() {
        let (mut m, [trunk, _, leaf]) = sample();
        let limb = |on, x: f32| Limb {
            on,
            number: None,
            roll: 0.,
            points: vec![[0., 0., 0., 0.2], [x, 2., 0., 0.1]],
        };
        m.generator_mut(trunk).unwrap().drawn = vec![limb(None, 1.), limb(Some(0), 2.)];
        assert_eq!(Model::from_json(&m.to_json()).unwrap(), m);
        for bad in [
            vec![limb(Some(0), 1.)],
            vec![limb(None, 1e6)],
            vec![Limb {
                on: None,
                number: None,
                roll: 0.,
                points: vec![[0., 0., 0., 0.2]; 2],
            }],
            vec![limb(None, 1.); crate::MAX_LIMBS + 1],
        ] {
            let mut m = m.clone();
            m.generator_mut(trunk).unwrap().drawn = bad;
            assert!(Model::from_json(&m.to_json()).is_err());
        }
        m.generator_mut(leaf).unwrap().drawn = vec![limb(None, 1.)];
        assert!(Model::from_json(&m.to_json()).is_err(), "leaves have none");
    }

    fn sample() -> (Model, [GeneratorId; 3]) {
        let mut m = Model::new("Test");
        let trunk = m.add(Kind::Branch, "Trunk", m.root()).unwrap();
        let twig = m.add(Kind::Branch, "Twigs", trunk).unwrap();
        let leaf = m.add(Kind::Leaf, "Leaves", twig).unwrap();
        (m, [trunk, twig, leaf])
    }

    #[test]
    fn files_hold_only_what_was_changed() {
        let (mut m, [trunk, ..]) = sample();
        let g = m.generator_mut(trunk).unwrap();
        g.set_number("length", 7.5);
        g.set_number("gnarl", 5.);
        g.set_number("gnarl", 18.);
        g.set_choice("mode", "interval");
        g.change("radius", |s| s.variance = Some(0.2));
        assert_eq!(
            g.settings.keys().collect::<Vec<_>>(),
            ["length", "mode", "radius"]
        );
        assert_eq!(Model::from_json(&m.to_json()).unwrap(), m);
    }

    #[test]
    fn settings_stay_in_their_range() {
        let (mut m, [trunk, ..]) = sample();
        let g = m.generator_mut(trunk).unwrap();
        g.set_number("length", 1e9);
        assert_eq!(g.number("length"), 60.);
        g.set_number("length", f32::NAN);
        assert_eq!(g.number("length"), 2.);
        g.set_choice("mode", "nonsense");
        assert_eq!(g.choice("mode"), "count");
        g.set_number("no such key", 1.);
        assert!(g.settings.is_empty());
    }

    #[test]
    fn the_hierarchy_stays_a_tree() {
        let (mut m, [trunk, twig, leaf]) = sample();
        assert!(m.add(Kind::Leaf, "", m.root()).is_err());
        assert!(m.add(Kind::Branch, "", leaf).is_err());
        assert!(m.move_to(trunk, twig).is_err());
        let copy = m.duplicate(twig).unwrap();
        assert_eq!(m.generators().len(), 6);
        assert_eq!(m.generator(copy).unwrap().parent, Some(trunk));
        // The trunk moves behind the copy, which is later in the list.
        let bough = m.add(Kind::Branch, "Bough", trunk).unwrap();
        m.move_to(twig, bough).unwrap();
        m.check().unwrap();
        m.remove(&[bough, m.root()]);
        assert!(m.generator(leaf).is_none() && m.generator(copy).is_some());
        m.check().unwrap();
        let new = m.add(Kind::Branch, "", trunk).unwrap();
        assert!(new.0 > bough.0);
    }

    #[test]
    fn damaged_files_are_refused() {
        let (m, _) = sample();
        let text = m.to_json();
        let with = |from: &str, to: &str| {
            assert!(text.contains(from), "{from}");
            Model::from_json(&text.replacen(from, to, 1))
        };
        assert!(matches!(
            with("\"format\": 1", "\"format\": 9, \"new\": 1"),
            Err(ModelError::TooNew(9))
        ));
        // In a circle, on nothing, on itself.
        for (from, to) in [
            ("\"parent\": 0", "\"parent\": 2"),
            ("\"parent\": 0", "\"parent\": 77"),
            ("\"parent\": 0", "\"parent\": 1"),
            ("\"id\": 3", "\"id\": 2"),
            ("\"next\": 4", "\"next\": 1"),
            ("\"kind\": \"tree\"", "\"kind\": \"leaf\""),
            (
                "\"seed\": 3",
                "\"seed\": 3, \"settings\": {\"size\": {\"value\": -4}}",
            ),
            (
                "\"seed\": 3",
                "\"seed\": 3, \"settings\": {\"size\": {\"value\": \"big\"}}",
            ),
            ("\"seed\": 3", "\"seed\": 3, \"settings\": {\"colour\": {}}"),
            (
                "\"seed\": 3",
                "\"seed\": 3, \"settings\": {\"fold\": {\"variance\": 0.5}}",
            ),
        ] {
            assert!(with(from, to).is_err(), "{to}");
        }
        assert!(Model::from_json("").is_err());
        assert!(Model::from_json("{\"format\": 1}").is_err());
    }
}
