//! What it takes to draw limbs by hand: the wood around them, limbs that grew by chance as if
//! they had been drawn, and bending one without tearing off what is on it.
use crate::chance::child;
use crate::grow::{EXTRA, begins, between, frame, name, roll};
use crate::{Limits, Part, Plant, Shape, grow};
use glam::{Quat, Vec3, Vec4};
use tree_model::{Generator, GeneratorId, Kind, Limb, MAX_LIMBS, Model};

/// The limbs of one generator and the branches that they grow on, without anything else.
pub struct Skeleton {
    /// What has grown, in metres, with the scale of the plant.
    pub plant: Plant,
    generator: u32,
    parent: u32,
}
impl Skeleton {
    /// Grows the limbs of a generator of branches, whether they were drawn or not.
    pub fn new(model: &Model, id: GeneratorId) -> Option<Self> {
        let place = |id| model.generators().iter().position(|g| g.id == id);
        let g = model.generator(id).filter(|g| g.kind == Kind::Branch)?;
        let (generator, parent) = (place(id)? as u32, place(g.parent?)? as u32);
        let mut small = model.clone();
        // Limbs are drawn on the grown plant.
        small.life = Default::default();
        let forks = |g: &Generator| g.kind == Kind::Branch && g.choice("mode") == "tip";
        for g in model.generators() {
            let below = model.is_within(id, g.id);
            // A branch is thicker where another one goes on from its tip.
            let shapes = forks(g) && g.parent.is_some_and(|p| model.is_within(id, p));
            if let Some(of) = small.generator_mut(g.id) {
                of.hidden = !below && (g.hidden || !shapes);
            }
        }
        Some(Self {
            plant: grow(&small, Limits::default()),
            generator,
            parent,
        })
    }
    fn of(&self, generator: u32) -> impl Iterator<Item = &Part> {
        let parts = self.plant.parts.iter();
        parts.filter(move |p| p.generator == generator)
    }
    /// The limbs. Those that were drawn are in the same order as in the model.
    pub fn limbs(&self) -> impl Iterator<Item = &Part> {
        self.of(self.generator)
    }
    /// What they grow on. Nothing if that is the ground.
    pub fn hosts(&self) -> impl Iterator<Item = &Part> {
        self.of(self.parent)
    }
}

/// The limbs of a generator as if someone had drawn them, with the same twigs on them. If
/// there are more than can be drawn, it says how many.
pub fn trace(model: &Model, id: GeneratorId) -> Result<Vec<Limb>, usize> {
    let (Some(g), Some(skeleton)) = (model.generator(id), Skeleton::new(model, id)) else {
        return Ok(Vec::new());
    };
    if !g.drawn.is_empty() {
        return Ok(g.drawn.clone());
    }
    let count = skeleton.limbs().count();
    if count > MAX_LIMBS {
        return Err(count);
    }
    let plant = &skeleton.plant;
    let scale = model.generators()[0].number("scale").max(1e-6);
    let (flare, flare_height) = (g.number("flare"), g.number("flare_height") * scale);
    let first = plant
        .parts
        .iter()
        .position(|p| p.generator == skeleton.generator);
    let first = first.unwrap_or(0);
    let limbs = skeleton.limbs().map(|part| {
        let Shape::Branch(b) = part.shape else {
            return None;
        };
        let spine = plant.spine(part);
        let step = b.length / (spine.len().max(2) - 1) as f32;
        let points = spine.iter().enumerate().map(|(i, p)| {
            // The foot is widened by the settings, also when it is drawn.
            let foot = libm::expf(-(i as f32 * step) / flare_height.max(1e-6));
            let radius = (p.radius - b.radius * flare * foot) / scale;
            (p.position / scale)
                .extend(radius.clamp(1e-4, 10.))
                .to_array()
        });
        let points = thinned(&points.collect::<Vec<_>>(), b.length / scale * 0.008);
        let on = part
            .parent
            .filter(|p| plant.parts[*p as usize].generator == part.generator);
        let host = part.parent.map_or_else(
            || child(0, u64::from(model.seed)),
            |p| plant.parts[p as usize].key,
        );
        let family = child(host, name(g));
        // Its number is not kept, but there are few that it can be.
        let numbers = (0..4096_u32).flat_map(|n| (0..32).map(move |m| n * 512 + m));
        // With those that a brush added.
        let more = |n: u32| (0..4).map(move |i| EXTRA as u32 + n * 4 + i);
        let extra = (0..1024_u32).flat_map(move |n| (0..32).flat_map(move |m| more(n * 512 + m)));
        let mut numbers = numbers.clone().take(8192).chain(extra).chain(numbers);
        Some(Limb {
            on: on.map(|on| (on as usize - first) as u16),
            number: numbers.find(|n| child(family, u64::from(*n)) == part.key),
            // What grows on it stays on the side where it is.
            roll: roll(spine[0].rotation * Vec3::Z, spine[0].rotation),
            points,
        })
    });
    Ok(limbs.flatten().collect())
}

/// Leaves out the points of a path that a smooth line through the others passes anyway,
/// within `gap` metres. Both ends stay, and never more points than a limb can have.
pub fn thinned(points: &[[f32; 4]], gap: f32) -> Vec<[f32; 4]> {
    const MOST: usize = 32;
    let mut gap = gap.max(1e-3);
    loop {
        let mut keep = vec![false; points.len()];
        let mut open = vec![(0, points.len() - 1)];
        while let Some((from, to)) = open.pop() {
            (keep[from], keep[to]) = (true, true);
            let (a, b) = (Vec4::from(points[from]), Vec4::from(points[to]));
            let way = b - a;
            let off = |i: usize| {
                let p = Vec4::from(points[i]) - a;
                let t = (p.dot(way) / way.length_squared().max(1e-12)).clamp(0., 1.);
                p.distance(way * t)
            };
            let far = (from + 1..to).max_by(|&a, &b| off(a).total_cmp(&off(b)));
            if let Some(far) = far.filter(|&i| off(i) > gap) {
                open.extend([(from, far), (far, to)]);
            }
        }
        let mut out: Vec<[f32; 4]> = Vec::new();
        for (p, _) in points.iter().zip(&keep).filter(|(_, keep)| **keep) {
            let near = |q: &[f32; 4]| (0..3).all(|i| (p[i] - q[i]).abs() <= 2e-3);
            if !out.last().is_some_and(near) {
                out.push(*p);
            }
        }
        if out.len() <= MOST {
            return out;
        }
        gap *= 1.5;
    }
}

/// The place on a drawn path that is closest to `p`: after which point, and how far to the
/// next one.
pub fn closest(points: &[[f32; 4]], p: Vec3) -> (usize, f32) {
    const FINE: usize = 24;
    let all =
        (0..points.len() - 1).flat_map(|i| (0..=FINE).map(move |k| (i, k as f32 / FINE as f32)));
    let gap = |&(i, t): &(usize, f32)| between(points, i, t).truncate().distance_squared(p);
    all.min_by(|a, b| gap(a).total_cmp(&gap(b)))
        .unwrap_or((0, 0.))
}

/// A place on a drawn path, as [`closest`] gives it, with the radius there.
pub fn on_path(points: &[[f32; 4]], (i, t): (usize, f32)) -> [f32; 4] {
    between(points, i, t).to_array()
}

/// Moves the points of a drawn limb, and all drawn limbs that grow on it with the wood below
/// them. `points` has as many as before.
pub fn bend(model: &mut Model, id: GeneratorId, limb: usize, points: Vec<[f32; 4]>) {
    let all: Vec<Limb> = match model.generator(id) {
        Some(g) if limb < g.drawn.len() => g.drawn.clone(),
        _ => return,
    };
    let old = &all[limb].points;
    let carried = |of: &Limb| -> Option<Vec<[f32; 4]>> {
        let base = Vec4::from(of.points[0]).truncate();
        let place = closest(old, base);
        let by = between(&points, place.0, place.1) - between(old, place.0, place.1);
        let by = by.truncate().extend(0.);
        let moved = of.points.iter().map(|p| (Vec4::from(*p) + by).to_array());
        (by.length_squared() > 0.).then(|| moved.collect())
    };
    let on = attached(model, id, limb).into_iter();
    let next = on.filter_map(|(id, i)| {
        let points = carried(&model.generator(id)?.drawn[i])?;
        Some((id, i, points))
    });
    let next: Vec<_> = next.collect();
    if let Some(g) = model.generator_mut(id) {
        g.drawn[limb].points = points;
    }
    for (id, limb, points) in next {
        bend(model, id, limb, points);
    }
}

/// The drawn limbs that grow on another one, not those on them in turn.
fn attached(model: &Model, id: GeneratorId, limb: usize) -> Vec<(GeneratorId, usize)> {
    let Some(all) = model.generator(id).map(|g| &g.drawn) else {
        return Vec::new();
    };
    let own = all.iter().enumerate();
    let own = own.filter(|(_, l)| l.on == Some(limb as u16));
    let mut out: Vec<_> = own.map(|(i, _)| (id, i)).collect();
    let gap = |of: &Limb, p: Vec3| {
        let (i, t) = closest(&of.points, p);
        between(&of.points, i, t).truncate().distance_squared(p)
    };
    for g in model.generators().iter().filter(|g| g.parent == Some(id)) {
        for (i, on) in g.drawn.iter().enumerate().filter(|(_, l)| l.on.is_none()) {
            let base = Vec4::from(on.points[0]).truncate();
            let host =
                (0..all.len()).min_by(|&a, &b| gap(&all[a], base).total_cmp(&gap(&all[b], base)));
            if host == Some(limb) {
                out.push((g.id, i));
            }
        }
    }
    out
}

/// Turns a drawn limb around a place in one piece, with everything that grows on it.
pub fn turn(model: &mut Model, id: GeneratorId, limb: usize, around: Vec3, by: Quat) {
    let next = attached(model, id, limb);
    let Some(limb) = model.generator_mut(id).and_then(|g| g.drawn.get_mut(limb)) else {
        return;
    };
    let before = begins(&limb.points);
    let turned = by * frame(before) * Quat::from_rotation_z(limb.roll);
    for p in &mut limb.points {
        let to = around + by * (Vec4::from(*p).truncate() - around);
        *p = to.extend(p[3]).to_array();
    }
    limb.roll = roll(by * before, turned);
    for (id, limb) in next {
        turn(model, id, limb, around, by);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_model::examples::EXAMPLES;

    /// Whoever begins to draw keeps the tree that was there.
    #[test]
    fn traced_limbs_look_like_those_that_grew() {
        for (name, generator) in [
            ("Oak", 1),
            ("Oak", 3),
            ("Birch", 2),
            ("Shrub", 1),
            ("Low-poly tree", 2),
        ] {
            let of = EXAMPLES.iter().find(|e| e.name == name).unwrap();
            let mut m = (of.model)();
            m.generator_mut(m.root()).unwrap().set_number("scale", 1.5);
            let id = m.generators()[generator].id;
            let before = grow(&m, Limits::default());
            let limbs = trace(&m, id).unwrap();
            Limb::check(&limbs).unwrap();
            assert!(
                !limbs.is_empty() && limbs.iter().all(|l| l.number.is_some()),
                "{name}"
            );
            let g = m.generator_mut(id).unwrap();
            g.drawn = limbs;
            g.set_number("repeat", 0.);
            let after = grow(&m, Limits::default());
            let limbs = |p: &Plant| -> Vec<Part> {
                let parts = p.parts.iter().filter(|p| p.generator == generator as u32);
                parts.copied().collect()
            };
            let (a, b) = (limbs(&before), limbs(&after));
            assert_eq!(a.len(), b.len());
            for (a, b) in a.iter().zip(&b) {
                assert_eq!((a.key, a.parent), (b.key, b.parent), "{name}");
                for t in [0., 0.3, 0.6, 1.] {
                    let [p, q] = [before.sample(a, t), after.sample(b, t)].map(Option::unwrap);
                    let gap = p.position.distance(q.position);
                    assert!(gap < 0.25, "{name}: {gap} at {t}");
                    // Twigs stay on their side.
                    let side = |p: crate::Point| p.rotation * Vec3::X;
                    let off = side(p).distance(side(q));
                    assert!(off < 0.6, "{name}: {off} at {t}");
                    let thick = (p.radius - q.radius).abs();
                    assert!(thick < 0.04 + p.radius * 0.2, "{name}: {thick} at {t}");
                }
            }
        }
    }

    #[test]
    fn limbs_move_with_what_they_grow_on() {
        let of = EXAMPLES.iter().find(|e| e.name == "Sakura").unwrap();
        let mut m = (of.model)();
        let ids: Vec<_> = m
            .generators()
            .iter()
            .filter(|g| !g.drawn.is_empty())
            .map(|g| g.id)
            .collect();
        assert_eq!(ids.len(), 2, "a trunk and its limbs");
        let bases = |m: &Model| -> Vec<Vec3> {
            let limbs = &m.generator(ids[1]).unwrap().drawn;
            limbs
                .iter()
                .map(|l| Vec4::from(l.points[0]).truncate())
                .collect()
        };
        let before = bases(&m);
        let by = Vec4::new(1., 0., 0.5, 0.);
        let points = m.generator(ids[0]).unwrap().drawn[0].points.clone();
        let points = points.iter().map(|p| (Vec4::from(*p) + by).to_array());
        let points = points.collect();
        bend(&mut m, ids[0], 0, points);
        for (a, b) in before.iter().zip(bases(&m)) {
            assert!((b - *a).distance(by.truncate()) < 1e-3);
        }
        Limb::check(&m.generator(ids[1]).unwrap().drawn).unwrap();
        // Nothing moves where the wood stays.
        let mut points = m.generator(ids[1]).unwrap().drawn[0].points.clone();
        points.last_mut().unwrap()[1] += 1.;
        let before = bases(&m);
        bend(&mut m, ids[1], 0, points);
        assert_eq!(before, bases(&m));
    }

    /// Everything on a limb goes around with it, whether it was drawn or grew by chance.
    #[test]
    fn limbs_turn_in_one_piece() {
        let of = EXAMPLES.iter().find(|e| e.name == "Sakura").unwrap();
        let mut m = (of.model)();
        let place = |name| m.generators().iter().position(|g| g.name == name).unwrap();
        let (trunk, boughs) = (place("Trunk"), place("Boughs") as u32);
        let id = m.generators()[trunk].id;
        let before = grow(&m, Limits::default());
        let points = &m.generator(id).unwrap().drawn[0].points;
        let [base, tip] = [points[0], points[points.len() - 1]].map(|p| Vec4::from(p).truncate());
        let by = Quat::from_axis_angle((tip - base).normalize(), 1.);
        turn(&mut m, id, 0, base, by);
        let after = grow(&m, Limits::default());
        let bases = |p: &Plant| -> Vec<(u64, Vec3, Vec3)> {
            let parts = p.parts.iter().filter(|p| p.generator == boughs);
            let start = |b: &Part| p.sample(b, 0.).unwrap();
            let side = |b: &Part| start(b).rotation * Vec3::Z;
            parts.map(|b| (b.key, start(b).position, side(b))).collect()
        };
        let (a, b) = (bases(&before), bases(&after));
        assert!(a.len() > 50 && a.len() == b.len());
        for (a, b) in a.iter().zip(&b) {
            assert_eq!(a.0, b.0);
            assert!((base + by * (a.1 - base)).distance(b.1) < 1e-2);
            assert!((by * a.2).distance(b.2) < 2e-2, "{:?}", (by * a.2, b.2));
        }
    }

    #[test]
    fn straight_paths_need_two_points() {
        let line: Vec<[f32; 4]> = (0..50).map(|i| [0., i as f32 * 0.1, 0., 0.1]).collect();
        assert_eq!(thinned(&line, 0.01).len(), 2);
        let wild: Vec<[f32; 4]> = (0..900)
            .map(|i| [(i as f32 * 0.7).sin(), i as f32 * 0.01, 0., 0.1])
            .collect();
        let few = thinned(&wild, 0.);
        assert!((2..=32).contains(&few.len()));
        assert_eq!((few[0], few[few.len() - 1]), (wild[0], wild[899]));
    }
}
