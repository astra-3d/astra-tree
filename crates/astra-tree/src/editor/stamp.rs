//! Stamps: knots, hollows, mushrooms and stubs that are put on the bark with a click.
use super::brush::Field;
use super::document::Document;
use super::grower::Grown;
use super::hand::Tools;
use super::icons;
use super::viewer::Lens;
use astra::Point;
use astra::reactive::{Signal, batch, signal, untrack};
use astra::widgets::Icon;
use tree_grow::{Quat, Shape, Vec3, stamped};
use tree_mesh::{Quality, Surface, locate};
use tree_model::presets::preset;
use tree_model::properties::OF_THE_SURFACE;
use tree_model::{Generator, GeneratorId, Kind, Model, ModelError, Stamp};

/// How wide stamps can be, in percent of the branch.
pub const SIZES: (f64, f64) = (5., 120.);

/// What can be put on bark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Burl,
    Scar,
    Hollow,
    Mushrooms,
    Stub,
}
impl Thing {
    pub const ALL: [Self; 5] = [
        Self::Burl,
        Self::Scar,
        Self::Hollow,
        Self::Mushrooms,
        Self::Stub,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Burl => "Burl",
            Self::Scar => "Scar",
            Self::Hollow => "Hollow",
            Self::Mushrooms => "Mushrooms",
            Self::Stub => "Stub",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Burl => "A round swelling in the bark",
            Self::Scar => "A ring where a branch fell off",
            Self::Hollow => "A dark hole",
            Self::Mushrooms => "A few shelf mushrooms",
            Self::Stub => "What is left of a broken branch",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Self::Burl => icons::KNOT,
            Self::Scar => icons::SCAR,
            Self::Hollow => icons::HOLLOW,
            Self::Mushrooms => icons::MUSHROOM,
            Self::Stub => icons::STUB,
        }
    }
    /// The preset that it is made from, and what its generator is called.
    fn of(self) -> (&'static str, &'static str) {
        match self {
            Self::Burl => ("Burls", "Placed burls"),
            Self::Scar => ("Branch scars", "Placed scars"),
            Self::Hollow => ("Tree hollow", "Placed hollows"),
            Self::Mushrooms => ("Shelf mushrooms", "Placed mushrooms"),
            Self::Stub => ("Broken branches", "Placed stubs"),
        }
    }
    /// How far those of one click are from it, across and along in widths, and how large they
    /// are.
    fn parts(self) -> &'static [[f32; 3]] {
        match self {
            Self::Mushrooms => &[
                [0., 0., 1.],
                [0.35, 0.62, 0.72],
                [-0.42, -0.55, 0.8],
                [-0.2, 1.05, 0.5],
            ],
            _ => &[[0., 0., 1.]],
        }
    }
    /// How wide it is at the same setting, as not all look right as large as a hollow.
    fn share(self) -> f32 {
        match self {
            Self::Burl | Self::Hollow => 1.,
            Self::Scar => 0.8,
            Self::Mushrooms => 0.75,
            Self::Stub => 0.5,
        }
    }
}

/// A place on bark.
#[derive(Clone, Copy, PartialEq)]
pub struct Spot {
    pub place: Vec3,
    pub out: Vec3,
    /// Its generator, by the place in the model.
    generator: usize,
    /// How thick the branch is there, from the middle.
    pub radius: f32,
}
impl Spot {
    /// Points of a ring that lies on the bark.
    pub fn ring(&self, width: f32) -> Vec<Vec3> {
        let turn = Quat::from_rotation_arc(Vec3::Z, self.out);
        let place = |i: i32| {
            let (sin, cos) = (i as f32 / 24. * std::f32::consts::PI).sin_cos();
            self.place + turn * (Vec3::new(cos, sin, 0.) * width * 0.5)
        };
        (0..=48).map(place).collect()
    }
}

/// How stamps are set, and what is done with them.
#[derive(Clone, Copy)]
pub struct Stamps {
    pub thing: Signal<Thing>,
    /// In percent of the width of the branch.
    pub size: Signal<f64>,
    /// The bark under the pointer.
    pub at: Signal<Option<Spot>>,
    /// The one that was put last, or clicked: its generator and its number.
    pub chosen: Signal<Option<(GeneratorId, u32)>>,
}
impl Stamps {
    pub fn new() -> Self {
        Self {
            thing: signal(Thing::Hollow),
            size: signal(40.),
            at: signal(None),
            chosen: signal(None),
        }
    }
    pub fn resize(self, by: f64) {
        self.size.update(|s| *s = (*s * by).clamp(SIZES.0, SIZES.1));
    }
    /// How wide a new one gets, in metres.
    pub fn width(self, on: &Spot) -> f32 {
        on.radius * 2. * self.size.get() as f32 / 100. * self.thing.get().share()
    }
}

/// The bark that is seen at a point, through all leaves.
pub fn bark(model: &Model, field: &Field, grown: &Grown, lens: &Lens, p: Point) -> Option<Spot> {
    let (eye, way) = lens.through(p);
    let mesh = &grown.mesh;
    let mut best: Option<(f32, Vec3, usize)> = None;
    for section in &mesh.sections {
        let g = model.generators().get(section.generator as usize);
        if section.surface != Surface::Bark || g.is_none_or(|g| g.kind != Kind::Branch) {
            continue;
        }
        for t in mesh.indices[section.range()].as_chunks::<3>().0 {
            let corner = |i: usize| Vec3::from(mesh.vertices[t[i] as usize].position);
            let a = corner(0);
            let (u, v) = (corner(1) - a, corner(2) - a);
            let across = way.cross(v);
            let size = u.dot(across);
            // Only what faces the camera.
            if size <= 1e-12 {
                continue;
            }
            let from = eye - a;
            let x = from.dot(across) / size;
            let up = from.cross(u);
            let y = way.dot(up) / size;
            let far = v.dot(up) / size;
            let inside = x >= 0. && y >= 0. && x + y <= 1. && far > 0.;
            if inside && best.is_none_or(|b| far < b.0) {
                best = Some((far, u.cross(v), section.generator as usize));
            }
        }
    }
    let (far, out, generator) = best?;
    let place = eye + way * far;
    let (_, radius) = branch(field, generator, place)?;
    Some(Spot {
        place,
        out: out.normalize_or(-way),
        generator,
        radius,
    })
}
/// The branch of a generator that a place belongs to, and how thick it is there.
fn branch(field: &Field, generator: usize, p: Vec3) -> Option<(usize, f32)> {
    let parts = field.plant.parts.iter().enumerate();
    let parts = parts.filter(|(_, part)| part.generator as usize == generator);
    let near = parts.flat_map(|(i, part)| {
        field.plant.spine(part).windows(2).map(move |w| {
            let (a, way) = (w[0].position, w[1].position - w[0].position);
            let t = ((p - a).dot(way) / way.length_squared().max(1e-12)).clamp(0., 1.);
            let radius = w[0].radius + (w[1].radius - w[0].radius) * t;
            ((a + way * t).distance(p) - radius, i, radius)
        })
    });
    near.min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, i, radius)| (i, radius))
}

/// Where a stamp is on the bark, the way out from there, and its width, in metres.
fn seen(field: &Field, g: &Generator, s: &Stamp) -> Option<(Vec3, Vec3, f32)> {
    let key = stamped(g, s);
    let part = field.plant.parts.iter().find(|p| p.key == key)?;
    let on = &field.plant.parts[part.parent? as usize];
    let on = field.plant.sample(on, s.place)?;
    let out = on.rotation * Vec3::new(s.around.cos(), s.around.sin(), 0.);
    Some((on.position + out * on.radius, out, s.size * field.scale))
}
/// The ring around a stamp.
pub fn ring_of(model: &std::rc::Rc<Model>, of: (GeneratorId, u32)) -> Option<Vec<Vec3>> {
    let g = model.generator(of.0)?;
    let s = g.stamped.iter().find(|s| s.number == of.1)?;
    let (place, out, width) = seen(&Field::of(model), g, s)?;
    let spot = Spot {
        // Before the bark, which is uneven.
        place: place + out * width * 0.2,
        out,
        generator: 0,
        radius: 0.,
    };
    Some(spot.ring(width * 1.15))
}
/// The stamp at a place, if there is one.
fn at(model: &Model, field: &Field, p: Vec3) -> Option<(GeneratorId, u32)> {
    let mut best: Option<(f32, (GeneratorId, u32))> = None;
    for g in model.generators() {
        for s in &g.stamped {
            let Some((place, _, width)) = seen(field, g, s) else {
                continue;
            };
            let gap = place.distance(p) / width;
            if gap < 0.55 && best.is_none_or(|b| gap < b.0) {
                best = Some((gap, (g.id, s.number)));
            }
        }
    }
    best.map(|b| b.1)
}

/// The bark under the pointer now.
pub fn under(document: Document, lens: &Lens, p: Point) -> Option<Spot> {
    let model = document.model.get_untracked();
    let grown = document.grown.get_untracked()?;
    bark(&model, &Field::of(&model), &grown, lens, p)
}
/// Where to put something: the branch by its key, and the place on it.
fn settle(model: &std::rc::Rc<Model>, spot: &Spot, quality: Quality) -> Option<(u64, f32, f32)> {
    let field = Field::of(model);
    let (index, _) = branch(&field, spot.generator, spot.place)?;
    let (place, around) = locate(model, &field.plant, index, spot.place, quality)?;
    Some((field.plant.parts[index].key, place, around))
}

/// A press on bark. Returns the stamp that can be dragged now.
pub fn press((document, t): (Document, Tools), spot: &Spot, takes: bool) -> bool {
    let model = document.model.get_untracked();
    let old = at(&model, &Field::of(&model), spot.place);
    if takes {
        t.stamps.chosen.set(None);
        if let Some(old) = old {
            remove(document, old);
        }
        return false;
    }
    if old.is_some() {
        t.stamps.chosen.set(old);
        return true;
    }
    let quality = untrack(|| document.quality());
    let Some((on, place, around)) = settle(&model, spot, quality) else {
        return false;
    };
    let field = Field::of(&model);
    let length = field.plant.parts.iter().find(|p| p.key == on);
    let Some(Shape::Branch(branch)) = length.map(|p| p.shape) else {
        return false;
    };
    let thing = t.stamps.thing.get_untracked();
    let width = t.stamps.width(spot);
    let host = model.generators()[spot.generator].id;
    let mut added = None;
    document.step(|m| {
        let id = holder(m, thing, host)?;
        if let Some(g) = m.generator_mut(id) {
            for [across, along, size] in thing.parts() {
                let number = g.stamped.iter().map(|s| s.number + 1).max().unwrap_or(0);
                let around = around + across * width / spot.radius.max(1e-4);
                g.stamped.push(Stamp {
                    on,
                    number,
                    place: (place + along * width / branch.length).clamp(0., 1.),
                    around: (around / std::f32::consts::TAU).fract() * std::f32::consts::TAU,
                    size: (width * size / field.scale).clamp(1e-4, 20.),
                });
                added.get_or_insert((id, number));
            }
            Stamp::check(&g.stamped).map_err(ModelError::Hierarchy)?;
        }
        Ok(())
    });
    if let Some((id, _)) = added {
        batch(|| {
            document.select(id);
            t.stamps.chosen.set(added);
        });
    }
    false
}
/// The generator for something on the branches of another one, which is made if there is none.
fn holder(m: &mut Model, thing: Thing, on: GeneratorId) -> Result<GeneratorId, ModelError> {
    let (of, name) = thing.of();
    let Some(from) = preset(of) else {
        return Err(ModelError::Hierarchy("there is no such preset"));
    };
    let fits = |g: &&Generator| {
        let only = g.parent == Some(on) && g.kind == from.kind && !g.hidden;
        only && (g.name == name || !g.stamped.is_empty() && g.name == from.name)
    };
    if let Some(g) = m.generators().iter().find(fits) {
        return Ok(g.id);
    }
    let id = m.add(from.kind, name, on)?;
    let host = m.generator(on).cloned();
    if let Some(g) = m.generator_mut(id) {
        from.apply(g);
        g.set_number("count", 0.);
        if let Some(host) = host.filter(|_| from.kind == Kind::Branch) {
            // It is of the same wood.
            for key in OF_THE_SURFACE {
                match host.settings.get(*key) {
                    Some(own) => g.settings.insert((*key).into(), own.clone()),
                    None => g.settings.remove(*key),
                };
            }
            g.settings.remove("cards");
            (g.material, g.picture) = (host.material, host.picture.clone());
        }
    }
    if thing == Thing::Stub
        && let Some(torn) = preset("Torn end")
    {
        let end = m.add(torn.kind, "Torn ends", id)?;
        if let Some(g) = m.generator_mut(end) {
            torn.apply(g);
            g.set_choice("color", "#94795a");
        }
    }
    Ok(id)
}
/// Moves a stamp to another place on bark, as long as that is of the same generator.
pub fn shift(document: Document, of: (GeneratorId, u32), spot: &Spot) {
    let model = document.model.get_untracked();
    let host = model.generators()[spot.generator].id;
    if model.generator(of.0).and_then(|g| g.parent) != Some(host) {
        let text = "It can only be moved on branches of the same generator";
        document.note.set(Some((false, text.into())));
        return;
    }
    let Some((on, place, around)) = settle(&model, spot, untrack(|| document.quality())) else {
        return;
    };
    document.step(|m| {
        let g = m.generator_mut(of.0);
        let s = g.and_then(|g| g.stamped.iter_mut().find(|s| s.number == of.1));
        if let Some(s) = s {
            (s.on, s.place, s.around) = (on, place, around);
        }
        Ok(())
    });
}
/// Takes a stamp away, and its generator if nothing else is left of that.
pub fn remove(document: Document, of: (GeneratorId, u32)) {
    document.step(|m| {
        // Torn ends go with their stubs.
        let on = |g: &Generator| g.parent == Some(of.0) && g.kind != Kind::Cap;
        let bears = m.generators().iter().any(on);
        let Some(g) = m.generator_mut(of.0) else {
            return Ok(());
        };
        g.stamped.retain(|s| s.number != of.1);
        if g.stamped.is_empty() && g.number("count") == 0. && !bears {
            m.remove(&[of.0]);
        }
        Ok(())
    });
}

/// Takes all stamps of a generator away, and leaves its settings.
pub fn clear(document: Document, id: GeneratorId) {
    document.step(|m| {
        if let Some(g) = m.generator_mut(id) {
            g.stamped.clear();
        }
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::super::grower::{Job, once};
    use super::super::viewer::Eye;
    use super::*;
    use astra::Rect;
    use std::sync::Arc;
    use tree_model::examples::EXAMPLES;

    /// Everything can be put on a trunk, where it was clicked, moved, and taken away.
    #[test]
    fn stamps_go_where_someone_clicks() {
        let model = (EXAMPLES.iter().find(|e| e.name == "Sakura").unwrap().model)();
        let d = Document::new(model.clone());
        let t = Tools::new();
        let quality = d.quality();
        let grown = once(&Job { model, quality });
        d.grown.set(Some(Arc::new(grown)));
        let eye = Eye::framing([[-3., 0., -3.], [3., 7., 3.]]);
        let lens = Lens::new(eye, Rect::from_xywh(0., 0., 900., 600.));
        let field = Field::of(&d.model.get());
        let trunk = field.plant.parts[0];
        let seen_at = |place| {
            let middle = field.plant.sample(&trunk, place).unwrap().position;
            lens.see(middle).unwrap()
        };
        let [low, high] = [0.3, 0.6].map(seen_at);
        let host = d.model.get().generators()[1].id;
        for thing in Thing::ALL {
            t.stamps.thing.set(thing);
            let spot = under(d, &lens, low).unwrap();
            assert!(spot.out.dot(lens.forward()) < 0., "it faces the camera");
            assert!(!press((d, t), &spot, false), "nothing is there yet");
            let chosen = t.stamps.chosen.get().unwrap();
            let place = |of: (GeneratorId, u32)| {
                let m = d.model.get();
                let g = m.generator(of.0).unwrap();
                assert_eq!(g.parent, Some(host));
                let s = g.stamped.iter().find(|s| s.number == of.1).unwrap();
                seen(&Field::of(&m), g, s).unwrap()
            };
            let (at, _, width) = place(chosen);
            assert!(at.distance(spot.place) < 0.25, "{thing:?}: {at}");
            assert!((width - t.stamps.width(&spot)).abs() < 1e-3);
            // Now it is there, and can be taken somewhere else.
            assert!(press((d, t), &Spot { place: at, ..spot }, false));
            let up = under(d, &lens, high).unwrap();
            shift(d, chosen, &up);
            assert!(place(chosen).0.distance(up.place) < 0.25);
            let count = d.model.get().generators().len();
            for _ in thing.parts() {
                let g = d.model.get().generator(chosen.0).cloned().unwrap();
                remove(d, (g.id, g.stamped[0].number));
            }
            let own = if thing == Thing::Stub { 2 } else { 1 };
            assert_eq!(d.model.get().generators().len(), count - own);
        }
    }
}
