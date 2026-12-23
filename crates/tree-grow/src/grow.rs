use crate::chance::{child, salt, share, signed, wander};
use crate::{Blob, Branch, Canopy, Frond, Item, Leaf, Mark, Part, Plant, Point, Shape, Zone};
use glam::{Quat, Vec2, Vec3};
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use tree_model::{Curve, Effect, Generator, GeneratorId, Kind, Model, Stamp, Touch};

/// Where growing stops, as models can come from anyone and small numbers can ask for billions
/// of leaves.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Branches, leaves and all others together.
    pub parts: usize,
    /// Points of branches.
    pub points: usize,
}
impl Default for Limits {
    /// Far more than a tree for film has, in less than a gigabyte.
    fn default() -> Self {
        Self {
            parts: 1_000_000,
            points: 8_000_000,
        }
    }
}

/// A number with its variance and its curve over the parent, ready to be asked for often.
struct Number<'a> {
    value: f32,
    variance: f32,
    across: Option<&'a Curve>,
    salt: u64,
}
impl<'a> Number<'a> {
    fn of(generator: &'a Generator, key: &str) -> Self {
        Self {
            value: generator.number(key),
            variance: generator.variance(key),
            across: generator.across(key),
            salt: salt(key),
        }
    }
    /// For the part `key` that grows at `place`, from 0 to 1 between First and Last.
    fn at(&self, key: u64, place: f32) -> f32 {
        let factor = self.across.map_or(1., |c| c.at(place));
        self.value * factor * (1. + self.variance * signed(key, self.salt))
    }
}

/// What parts grow on.
#[derive(Clone, Copy)]
struct Host {
    key: u64,
    /// None is the ground.
    part: Option<u32>,
    length: f32,
    /// That of a zone, or 0.
    area: f32,
    phase: f32,
}

/// Where a new part starts.
struct Seat {
    key: u64,
    /// Where between First and Last it is, which is what curves over the parent go by.
    within: f32,
    /// The parent at that place. For the ground, a place on it with an endless radius.
    on: Point,
    /// Turn around the parent.
    around: f32,
    phase: f32,
}

/// What a generator knows about its place in the model.
struct Stage {
    index: u32,
    /// The name that those of its parts come from.
    own: u64,
    /// The radius of the ground.
    ground: f32,
    /// Something grows on the tips, so they must be thick enough to carry it.
    forked: bool,
    /// The size of this repeat compared to the first.
    fade: f32,
}

/// Parts to make: those of a generator where it stands in the model, or where a reference
/// repeats it.
struct Job {
    index: usize,
    /// The job whose parts these grow on. Only the ground has none.
    on: Option<usize>,
    /// Makes the parts of a reference differ from those that it repeats.
    salt: Option<u64>,
}
/// How many jobs there may be. References can repeat references, which adds up fast.
const MOST_JOBS: usize = 4096;

/// Lists all jobs, parents before their children.
struct Plan<'a> {
    generators: &'a [Generator],
    jobs: Vec<Job>,
    /// How many jobs and references are still allowed.
    left: usize,
}
impl<'a> Plan<'a> {
    /// Adds everything, or what a reference repeats: a generator with all that is on it, on the
    /// parts of a job.
    fn add(&mut self, only: Option<(GeneratorId, usize, u64)>) {
        let mut jobs = BTreeMap::new();
        for (index, g) in self.generators.iter().enumerate() {
            let (on, salt) = match (g.parent, only) {
                (_, Some((id, on, salt))) if id == g.id => (Some(on), Some(salt)),
                (None, None) => (None, None),
                (parent, _) => match parent.and_then(|p| jobs.get(&p)) {
                    Some(&on) => (Some(on), None),
                    None => continue,
                },
            };
            if g.hidden {
                continue;
            }
            if self.left == 0 {
                return;
            }
            self.left -= 1;
            if g.kind == Kind::Reference {
                if let (Some(target), Some(on)) = (g.target, on) {
                    self.add(Some((target, on, name(g))));
                }
                continue;
            }
            jobs.insert(g.id, self.jobs.len());
            self.jobs.push(Job { index, on, salt });
        }
    }
}
/// A name for a generator and its seed, from which those of its parts are made.
pub(crate) fn name(g: &Generator) -> u64 {
    child(u64::from(g.id.0), u64::from(g.seed))
}

/// Grows a plant. Equal models give equal plants, to the last bit.
pub fn grow(model: &Model, limits: Limits) -> Plant {
    let model = &*model.lived();
    let generators = model.generators();
    let mut plan = Plan {
        generators,
        jobs: Vec::with_capacity(generators.len()),
        left: MOST_JOBS,
    };
    plan.add(None);
    let mut plant = Plant {
        cut: plan.left == 0,
        ..Plant::default()
    };
    // The parts of each job, which are one range.
    let mut made: Vec<std::ops::Range<usize>> = Vec::with_capacity(plan.jobs.len());
    let is_fork = |g: &Generator| g.kind == Kind::Branch && g.choice("mode") == "tip";
    for job in &plan.jobs {
        let g = &generators[job.index];
        let start = plant.parts.len();
        if let Some(on) = job.on {
            let mut hosts = if generators[plan.jobs[on].index].kind == Kind::Tree {
                vec![Host {
                    key: child(0, u64::from(model.seed)),
                    part: None,
                    length: 0.,
                    area: 0.,
                    phase: 0.,
                }]
            } else {
                hosts(&plant, made[on].clone())
            };
            let carries_fork = (generators.iter())
                .filter(|child| child.parent == Some(g.id) && !child.hidden)
                .any(|child| {
                    is_fork(
                        child
                            .target
                            .and_then(|t| model.generator(t))
                            .unwrap_or(child),
                    )
                });
            let own = job.salt.map_or(name(g), |salt| child(name(g), salt));
            let repeats = g.number("repeat") as i32;
            for repeat in 0..=repeats {
                let from = plant.parts.len();
                let stage = Stage {
                    index: job.index as u32,
                    own,
                    ground: generators[0].number("ground"),
                    forked: carries_fork || is_fork(g) && repeat < repeats,
                    fade: (0..repeat).fold(1., |f, _| f * g.number("shrink")),
                };
                match g.kind {
                    // They have one place, so what a reference repeats grows by chance.
                    Kind::Branch if repeat == 0 && !g.drawn.is_empty() && job.salt.is_none() => {
                        draw(&mut plant, g, &stage, &hosts, limits);
                    }
                    Kind::Vine => climb(&mut plant, g, &stage, &hosts, limits),
                    Kind::Frond => unroll(&mut plant, g, &stage, &hosts, limits),
                    Kind::Shell | Kind::Canopy => cover(&mut plant, g, &stage, &hosts, limits),
                    Kind::Cap => close(&mut plant, g, &stage, &hosts, limits),
                    _ => populate(&mut plant, g, &stage, &hosts, limits),
                }
                if repeat == 0 && job.salt.is_none() && !g.stamped.is_empty() {
                    stamp(&mut plant, g, &stage, &hosts, limits);
                }
                if repeat < repeats {
                    hosts = self::hosts(&plant, from..plant.parts.len());
                }
            }
        }
        made.push(start..plant.parts.len());
    }
    let scale = generators[0].number("scale");
    if scale != 1. {
        resize(&mut plant, scale);
    }
    plant
}

/// The branches and zones among some parts, for others to grow on.
fn hosts(plant: &Plant, parts: std::ops::Range<usize>) -> Vec<Host> {
    let hosts = parts.filter_map(|at| match plant.parts[at].shape {
        Shape::Branch(b) => Some(Host {
            key: plant.parts[at].key,
            part: Some(at as u32),
            length: b.length,
            area: 0.,
            phase: plant.parts[at].phase,
        }),
        Shape::Zone(z) => Some(Host {
            key: plant.parts[at].key,
            part: Some(at as u32),
            length: 0.,
            area: PI * z.radius * z.radius * (1. - z.hole * z.hole),
            phase: plant.parts[at].phase,
        }),
        _ => None,
    });
    hosts.collect()
}

fn resize(plant: &mut Plant, scale: f32) {
    for p in &mut plant.points {
        p.position *= scale;
        p.radius *= scale;
        p.swing *= scale;
    }
    for part in &mut plant.parts {
        match &mut part.shape {
            Shape::Branch(b) => {
                b.length *= scale;
                b.radius *= scale;
            }
            Shape::Frond(f) => f.width *= scale,
            Shape::Leaf(l) => {
                l.position *= scale;
                l.size *= scale;
                l.swing *= scale;
            }
            Shape::Blob(b) => {
                b.position *= scale;
                b.size *= scale;
                b.swing *= scale;
            }
            Shape::Zone(z) => {
                z.position *= scale;
                z.radius *= scale;
                z.swing *= scale;
            }
            Shape::Mesh(m) => {
                m.position *= scale;
                m.size *= scale;
                m.swing *= scale;
            }
            Shape::Canopy(c) => c.size *= scale,
            Shape::Cap | Shape::Shell(_) => {}
            Shape::Knot(m) | Shape::Fin(m) => m.size *= scale,
        }
    }
}

impl Plant {
    /// The middle of a branch at a place from 0 at its base to 1 at its tip.
    pub fn sample(&self, part: &Part, place: f32) -> Option<Point> {
        let spine = self.spine(part);
        let x = place.clamp(0., 1.) * spine.len().checked_sub(1)? as f32;
        let i = (x as usize).min(spine.len().checked_sub(2)?);
        let t = x - i as f32;
        let (a, b) = (spine[i], spine[i + 1]);
        Some(Point {
            position: a.position.lerp(b.position, t),
            rotation: a.rotation.lerp(b.rotation, t),
            radius: a.radius + (b.radius - a.radius) * t,
            ridge: a.ridge + (b.ridge - a.ridge) * t,
            swing: a.swing + (b.swing - a.swing) * t,
        })
    }
    fn is_full(&mut self, limits: Limits) -> bool {
        let full = self.parts.len() >= limits.parts || self.points.len() >= limits.points;
        self.cut |= full;
        full
    }
}

/// The place where something grows.
fn seat(plant: &Plant, host: &Host, place: f32) -> Point {
    let on = host
        .part
        .and_then(|p| plant.sample(&plant.parts[p as usize], place));
    on.unwrap_or(Point {
        position: Vec3::ZERO,
        // Z, the direction of growth, points up.
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        radius: f32::INFINITY,
        ridge: 0.,
        swing: 0.,
    })
}

/// The place of something new on a zone, and its turn there. Zones share out their area by the
/// place from 0 in the middle to 1 at the rim, so parts are as dense everywhere.
fn seat_on(zone: &Zone, key: u64, place: f32, turn: f32) -> (Point, f32) {
    let by_chance = |what: &str| zone.scatter * signed(key, salt(what));
    let mut place = place + 0.5 * by_chance("scatter");
    if !(0. ..=1.).contains(&place) {
        place -= place.floor();
    }
    let hole = zone.hole * zone.hole;
    let r = (hole + (1. - hole) * place).sqrt();
    let turn = turn + PI * by_chance("scatter turn");
    // What leans away from a zone leans outwards.
    let (cos, sin) = libm::sincosf(turn);
    let (x, y) = (cos, -sin);
    // Round like a shield or a bowl, so that it is still not upright at the rim.
    let slope = 2. * r * zone.dome;
    let up = Vec3::new(x * slope, y * slope, 1.).normalize();
    let local = Vec3::new(x * r, y * r, (1. - r * r) * zone.dome) * zone.radius;
    let on = Point {
        position: zone.position + zone.rotation * local,
        rotation: (zone.rotation * Quat::from_rotation_arc(Vec3::Z, up)).normalize(),
        radius: f32::INFINITY,
        ridge: 0.,
        swing: zone.swing,
    };
    (on, turn + PI * by_chance("scatter lean"))
}

/// Numbers of parts that a brush adds start here, four for each part that grows anyway.
pub(crate) const EXTRA: u64 = 1 << 28;

/// A dab of a brush, where its branch is now.
#[derive(Clone, Copy)]
struct Dab {
    middle: Vec3,
    radius: f32,
    effect: Effect,
    amount: f32,
}
impl Dab {
    /// How much it does at a place.
    fn at(&self, p: Vec3) -> f32 {
        let t = (self.middle.distance(p) / self.radius * 2. - 1.).clamp(0., 1.);
        self.amount * (1. - t * t * (3. - 2. * t))
    }
}

/// The dabs of a brush on a generator.
struct Brushed(Vec<Dab>);
impl Brushed {
    fn new(plant: &Plant, g: &Generator) -> Self {
        let mut on: BTreeMap<u64, Option<usize>> = BTreeMap::new();
        on.extend(g.brushed.iter().filter_map(|t| Some((t.on?, None))));
        if !on.is_empty() {
            for (i, part) in plant.parts.iter().enumerate() {
                if let Some(place) = on.get_mut(&part.key) {
                    place.get_or_insert(i);
                }
            }
        }
        let dabs = g.brushed.iter().filter_map(|t| {
            let (from, turned) = match t.on {
                // Without its branch, there is nothing left to brush.
                Some(key) => {
                    let on = plant.sample(&plant.parts[(*on.get(&key)?)?], t.place)?;
                    (on.position, on.rotation)
                }
                None => (Vec3::ZERO, Quat::IDENTITY),
            };
            Some(Dab {
                middle: from + turned * Vec3::from(t.at),
                radius: t.radius,
                effect: match t.effect {
                    Effect::Comb(way) => Effect::Comb((turned * Vec3::from(way)).to_array()),
                    other => other,
                },
                amount: t.amount,
            })
        });
        Self(dabs.collect())
    }
    /// Those that reach something along a branch, or all for other parents.
    fn near(&self, spine: &[Point]) -> Self {
        let all = |f: fn(Vec3, Vec3) -> Vec3| spine.iter().map(|p| p.position).reduce(f);
        let (Some(low), Some(high)) = (all(Vec3::min), all(Vec3::max)) else {
            return Self(self.0.clone());
        };
        let reaches = |d: &&Dab| d.middle.clamp(low, high).distance(d.middle) < d.radius;
        Self(self.0.iter().filter(reaches).copied().collect())
    }
    /// How many parts there are at a place for each that grows without the brush.
    fn density(&self, p: Vec3) -> f32 {
        let dabs = self.0.iter().filter(|d| d.effect == Effect::Density);
        dabs.fold(1., |all, d| {
            let by = d.at(p);
            if by < 0. {
                all * (1. + by)
            } else {
                (all + by).min(1. + Touch::MOST)
            }
        })
    }
    /// The colour of parts there, and how much it covers.
    fn stain(&self, p: Vec3) -> Option<[u8; 4]> {
        let (mut color, mut cover) = (Vec3::ZERO, 0_f32);
        for d in &self.0 {
            let Effect::Color(new) = d.effect else {
                continue;
            };
            let by = d.at(p);
            if by > 0. {
                let both = cover + by - cover * by;
                color = color.lerp(Vec3::from(new.map(f32::from)), by / both);
                cover = both;
            } else {
                cover *= 1. + by;
            }
        }
        let [r, g, b] = color.to_array().map(|v| (v + 0.5) as u8);
        let cover = (cover * 255. + 0.5) as u8;
        (cover > 0).then_some([r, g, b, cover])
    }
    /// How large parts are there, compared to those without the brush.
    fn size(&self, p: Vec3) -> f32 {
        let dabs = self.0.iter().filter(|d| d.effect == Effect::Size);
        let size = dabs.fold(1., |all, d| {
            let by = d.at(p);
            all * if by < 0. { 1. + by * 0.5 } else { 1. + by }
        });
        size.clamp(0.25, 3.)
    }
    /// The way that parts are combed there. The shorter it is, the less they follow.
    fn comb(&self, p: Vec3) -> Vec3 {
        self.0.iter().fold(Vec3::ZERO, |all, d| match d.effect {
            Effect::Comb(way) => {
                let by = d.at(p);
                if by < 0. {
                    all * (1. + by)
                } else {
                    all.lerp(Vec3::from(way), by)
                }
            }
            _ => all,
        })
    }
    /// Changes the size and the way of a part that starts at `base`.
    fn change(&self, points: &mut [Point], shape: &mut Shape, base: Vec3) {
        if self.0.is_empty() {
            return;
        }
        let (size, comb) = (self.size(base), self.comb(base));
        if size != 1. {
            enlarge(points, shape, base, size);
        }
        let much = comb.length().min(1.);
        if much < 1e-3 {
            return;
        }
        let way = comb.normalize();
        // Never all of it, or they lie on each other.
        let turn = |from: Vec3, much: f32| {
            Quat::IDENTITY.slerp(Quat::from_rotation_arc(from, way), much * 0.9)
        };
        let lean = |rotation: &mut Quat, position: &mut Vec3| {
            let by = turn(*rotation * Vec3::Z, much);
            *rotation = (by * *rotation).normalize();
            *position = base + by * (*position - base);
        };
        match shape {
            // Like hair: more towards the tip.
            Shape::Branch(b) => {
                let points = &mut points[b.first as usize..];
                let last = points.len() - 1;
                let mut at = points[0].position;
                for i in 0..=last {
                    let step = points[(i + 1).min(last)].position - points[i].position;
                    let share = 0.35 + 0.65 * i as f32 / last as f32;
                    let by = turn(points[i].rotation * Vec3::Z, much * share);
                    points[i].rotation = (by * points[i].rotation).normalize();
                    points[i].position = at;
                    at += by * step;
                }
            }
            Shape::Leaf(l) => lean(&mut l.rotation, &mut l.position),
            Shape::Blob(b) => lean(&mut b.rotation, &mut b.position),
            Shape::Mesh(m) => lean(&mut m.rotation, &mut m.position),
            _ => {}
        }
    }
}

/// Numbers of stamped parts start here, above all others.
const STAMPS: u64 = 1 << 40;

/// The key of a stamped part.
pub fn stamped(g: &Generator, stamp: &Stamp) -> u64 {
    child(child(stamp.on, name(g)), STAMPS + u64::from(stamp.number))
}

/// Makes the parts that were put on certain places. Those whose branch is gone are left out.
fn stamp(plant: &mut Plant, g: &Generator, stage: &Stage, hosts: &[Host], limits: Limits) {
    let maker = Maker::new(g, stage);
    for s in &g.stamped {
        if plant.is_full(limits) {
            return;
        }
        let host = hosts.iter().find(|h| h.key == s.on && h.length > 0.);
        let Some(host) = host else { continue };
        let on = seat(plant, host, s.place);
        let key = stamped(g, s);
        let branch = g.kind == Kind::Branch;
        let mut seat = Seat {
            key,
            within: s.place,
            on,
            // Branches lean to where their X axis is turned from.
            around: s.around + if branch { FRAC_PI_2 } else { 0. },
            phase: host.phase,
        };
        if seat.on.swing < (seat.on.radius * 0.5).min(0.02) {
            seat.on.swing = 0.;
            seat.phase = share(key, salt("wind"));
        }
        let mut shape = maker.make(&mut plant.points, &seat, host);
        match &mut shape {
            Shape::Knot(m) | Shape::Fin(m) => {
                let width = s.size.min(on.radius * 2.);
                m.size *= width / m.size.x.max(1e-6);
            }
            Shape::Branch(b) => {
                let size = s.size * 0.5 / b.radius;
                enlarge(&mut plant.points, &mut shape, on.position, size);
            }
            _ => {}
        }
        plant.parts.push(Part {
            generator: stage.index,
            parent: host.part,
            key,
            place: s.place,
            phase: seat.phase,
            shape,
        });
    }
}

/// Makes a part that starts at `base` larger. Its points are the last ones.
fn enlarge(points: &mut [Point], shape: &mut Shape, base: Vec3, size: f32) {
    let away = |p: &mut Vec3| *p = base + (*p - base) * size;
    match shape {
        Shape::Branch(b) => {
            b.length *= size;
            b.radius *= size;
            for p in &mut points[b.first as usize..] {
                away(&mut p.position);
                p.radius *= size;
            }
        }
        // It stays on the bark.
        Shape::Leaf(l) => l.size *= size,
        Shape::Blob(b) => {
            away(&mut b.position);
            b.size *= size;
        }
        Shape::Mesh(m) => {
            away(&mut m.position);
            m.size *= size;
        }
        _ => {}
    }
}

/// Makes the parts of one generator on all of its parents.
fn populate(plant: &mut Plant, g: &Generator, stage: &Stage, hosts: &[Host], limits: Limits) {
    let count = Number::of(g, "count");
    let spiral = Number::of(g, "spiral");
    let knockout = Number::of(g, "knockout");
    let interval = g.number("interval");
    let mode = g.choice("mode");
    let (first, last) = (g.number("first"), g.number("last"));
    let (first, last) = match mode {
        "tip" => (1., 1.),
        _ => (first.min(last), first.max(last)),
    };
    let range = last - first;
    let spread = g.number("spread") * 0.5;
    let maker = Maker::new(g, stage);
    let brushed = Brushed::new(plant, g);
    for host in hosts {
        let spine = host.part.map(|p| plant.spine(&plant.parts[p as usize]));
        let brushed = brushed.near(spine.unwrap_or(&[]));
        // Nothing grows from the splinters of a broken branch.
        let torn = |p: u32| matches!(plant.parts[p as usize].shape, Shape::Branch(b) if b.broken);
        let end = if g.kind == Kind::Branch && host.part.is_some_and(torn) {
            0.9
        } else {
            1.
        };
        let family = child(host.key, stage.own);
        let many = (count.at(family, 0.) + 0.5) as usize;
        let (groups, together, step) = match mode {
            "tip" => (1, many, f32::INFINITY),
            "interval" => {
                // Relative to the parent, where the ground is a single place.
                let step = if host.area > 0. {
                    interval * interval / host.area
                } else if host.length > 0. {
                    interval / host.length
                } else {
                    f32::INFINITY
                };
                let together = g.number("together") as usize;
                ((range / step) as usize + 1, together, step)
            }
            _ => (many, 1, range / many.max(1) as f32),
        };
        let start = if mode == "count" { 0.5 } else { 0. };
        let phase = share(family, salt("phase")) * TAU;
        for group in 0..groups {
            for member in 0..together {
                if plant.is_full(limits) {
                    return;
                }
                let key = child(family, (group * 512 + member) as u64);
                let mut place = first + (group as f32 + start) * step.min(1.);
                if step.is_finite() {
                    place += spread * step * signed(key, salt("spread"));
                }
                let place = place.clamp(first, last);
                if place > end {
                    continue;
                }
                let within = if range > 0. {
                    (place - first) / range
                } else {
                    place
                };
                if share(key, knockout.salt) < knockout.at(key, within) {
                    continue;
                }
                let turn =
                    spiral.value * (group as f32 + spiral.variance * signed(key, spiral.salt));
                let around = phase + turn.to_radians() + TAU * member as f32 / together as f32;
                let seat_at = |plant: &Plant, key: u64, place: f32, around: f32| {
                    let mut on = seat(plant, host, place);
                    if host.part.is_none() && groups * together > 1 {
                        let r = stage.ground * share(key, salt("ground")).sqrt();
                        let (sin, cos) = libm::sincosf(share(key, salt("ground turn")) * TAU);
                        on.position = Vec3::new(cos * r, 0., sin * r);
                    }
                    match host.part.map(|p| plant.parts[p as usize].shape) {
                        Some(Shape::Zone(zone)) => seat_on(&zone, key, place, around),
                        _ => (on, around),
                    }
                };
                let put = |plant: &mut Plant, key, place, (on, around): (Point, f32)| {
                    let within = if range > 0. {
                        (place - first) / range
                    } else {
                        place
                    };
                    let mut seat = Seat {
                        key,
                        within,
                        on,
                        around,
                        phase: host.phase,
                    };
                    // Something new begins to swing where its parent stands still. The gap
                    // this leaves is inside the bark.
                    let thick = match host.part.map(|p| plant.parts[p as usize].shape) {
                        Some(Shape::Zone(zone)) => zone.radius,
                        _ => seat.on.radius,
                    };
                    if seat.on.swing < (thick * 0.5).min(0.02) {
                        seat.on.swing = 0.;
                        seat.phase = share(key, salt("wind"));
                    }
                    let mut shape = maker.make(&mut plant.points, &seat, host);
                    brushed.change(&mut plant.points, &mut shape, on.position);
                    if let Some(stain) = brushed.stain(on.position) {
                        plant.stains.insert(plant.parts.len() as u32, stain);
                    }
                    plant.parts.push(Part {
                        generator: stage.index,
                        parent: host.part,
                        key,
                        place,
                        phase: seat.phase,
                        shape,
                    });
                };
                let there = seat_at(plant, key, place, around);
                let density = brushed.density(there.0.position);
                let count = |plant: &mut Plant, by: i32| {
                    if let Some(host) = host.part {
                        *plant.changed.entry(host).or_default() += by;
                    }
                };
                if density >= 1. || share(key, salt("brush")) < density {
                    put(plant, key, place, there);
                } else {
                    count(plant, -1);
                }
                let more = (density - 1. + share(key, salt("brush more"))) as u64;
                for i in 0..if density > 1. { more } else { 0 } {
                    if plant.is_full(limits) {
                        return;
                    }
                    let number = EXTRA + (group * 512 + member) as u64 * 4 + i;
                    let key = child(family, number);
                    // Somewhere between this one and the next.
                    let off = if step.is_finite() {
                        step * signed(key, salt("spread"))
                    } else {
                        0.
                    };
                    let place = (place + off).clamp(first, last);
                    let there = seat_at(plant, key, place, share(key, salt("phase")) * TAU);
                    put(plant, key, place, there);
                    count(plant, 1);
                }
            }
        }
    }
}

/// Makes the limbs that someone drew. Only their paths are given; the settings of the generator
/// decide about their skin.
fn draw(plant: &mut Plant, g: &Generator, stage: &Stage, hosts: &[Host], limits: Limits) {
    let Some(host) = hosts.first() else { return };
    let Maker::Branch(maker) = Maker::new(g, stage) else {
        return;
    };
    let start = plant.parts.len();
    for (i, limb) in g.drawn.iter().enumerate() {
        if plant.is_full(limits) {
            return;
        }
        let mut path = smooth(&limb.points);
        let parent = limb.on.map(|on| (start + usize::from(on)) as u32);
        let parent = parent.or_else(|| nearest(plant, hosts, path[0].0));
        let key = match (limb.number, parent) {
            // As if it had grown there by chance.
            (Some(number), Some(on)) => {
                let family = child(plant.parts[on as usize].key, stage.own);
                child(family, u64::from(number))
            }
            (number, _) => {
                let number = number.map_or(i as u64, u64::from);
                child(child(host.key, stage.own), number)
            }
        };
        // It swings with the nearest place on its parent.
        let (mut place, mut swing, mut phase) = (0., 0., share(key, salt("wind")));
        if let Some(on) = parent.map(|p| plant.parts[p as usize]) {
            let spine = plant.spine(&on);
            let gap = |p: &Point| p.position.distance_squared(path[0].0);
            let near = (0..spine.len()).min_by(|&a, &b| gap(&spine[a]).total_cmp(&gap(&spine[b])));
            let near = near.unwrap_or(0);
            place = near as f32 / (spine.len().max(2) - 1) as f32;
            if spine[near].swing >= (spine[near].radius * 0.5).min(0.02) {
                (swing, phase) = (spine[near].swing, on.phase);
            }
            path[0].0 = rooted(path[0].0, &spine[near]);
        }
        let shape = maker.follow(&mut plant.points, &path, limb.roll, swing);
        plant.parts.push(Part {
            generator: stage.index,
            parent,
            key,
            place,
            phase,
            shape: Shape::Branch(shape),
        });
    }
}

/// Where a limb begins that was drawn from `start` on. Whoever draws one starts at the edge of the
/// trunk, but its open end has to be inside. One that begins far away was meant to.
fn rooted(start: Vec3, on: &Point) -> Vec3 {
    let along = on.rotation * Vec3::Z;
    let off = start - on.position;
    let out = off - along * off.dot(along);
    let (far, deep) = (out.length(), 0.3 * on.radius);
    if far <= deep || far > 2.5 * on.radius {
        return start;
    }
    start - out * (1. - deep / far)
}

/// The parent among `hosts` that passes closest to a place, unless they are the ground.
fn nearest(plant: &Plant, hosts: &[Host], place: Vec3) -> Option<u32> {
    let gap = |part: u32| {
        let spine = plant.spine(&plant.parts[part as usize]);
        let gaps = spine.iter().map(|p| p.position.distance_squared(place));
        gaps.fold(f32::INFINITY, f32::min)
    };
    let parts = hosts.iter().filter_map(|h| h.part);
    if hosts.len() < 2 {
        return parts.min();
    }
    let gaps = parts.map(|part| (gap(part), part));
    gaps.min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, part)| part)
}

/// A place between the points `i` and `i + 1` of a smooth path, and the radius there.
pub(crate) fn between(points: &[[f32; 4]], i: usize, t: f32) -> glam::Vec4 {
    let last = points.len() - 1;
    let at = |i: usize| glam::Vec4::from(points[i]);
    let (a, b) = (at(i), at(i + 1));
    // The ends go on as they came.
    let before = if i > 0 { at(i - 1) } else { a * 2. - b };
    let after = if i + 2 <= last { at(i + 2) } else { b * 2. - a };
    let (u, v) = ((b - before) * 0.5, (after - a) * 0.5);
    let (t2, t3) = (t * t, t * t * t);
    let mut p = a * (2. * t3 - 3. * t2 + 1.)
        + u * (t3 - 2. * t2 + t)
        + b * (3. * t2 - 2. * t3)
        + v * (t3 - t2);
    // Thickness never swings past what was drawn.
    p.w = p.w.clamp(a.w.min(b.w), a.w.max(b.w));
    p
}

/// How a drawn limb that is not rolled is turned where it begins.
pub(crate) fn frame(direction: Vec3) -> Quat {
    let rest = Quat::from_rotation_x(-FRAC_PI_2);
    (Quat::from_rotation_arc(rest * Vec3::Z, direction) * rest).normalize()
}
/// How far `turned` is rolled around `direction`, compared to a limb that is not.
pub(crate) fn roll(direction: Vec3, turned: Quat) -> f32 {
    let off = frame(direction).conjugate() * turned;
    let roll = 2. * libm::atan2f(off.z, off.w);
    // From -π to π.
    libm::remainderf(roll, TAU)
}
/// The way that a drawn limb begins.
pub(crate) fn begins(points: &[[f32; 4]]) -> Vec3 {
    let path = smooth(points);
    (path[1].0 - path[0].0).normalize_or(Vec3::Y)
}

/// A smooth path through points, with even steps, and the radius along it.
fn smooth(points: &[[f32; 4]]) -> Vec<(Vec3, f32)> {
    const FINE: usize = 24;
    let mut fine = vec![glam::Vec4::from(points[0])];
    for i in 0..points.len() - 1 {
        fine.extend((1..=FINE).map(|k| between(points, i, k as f32 / FINE as f32)));
    }
    let mut far = vec![0.];
    for w in fine.windows(2) {
        let step = w[0].truncate().distance(w[1].truncate());
        far.push(far[far.len() - 1] + step);
    }
    let length = far[far.len() - 1];
    let n = steps(length);
    let mut i = 0;
    (0..=n)
        .map(|k| {
            let d = length * k as f32 / n as f32;
            while i + 2 < far.len() && far[i + 1] < d {
                i += 1;
            }
            let t = ((d - far[i]) / (far[i + 1] - far[i]).max(1e-9)).clamp(0., 1.);
            let p = fine[i].lerp(fine[i + 1], t);
            (p.truncate(), p.w)
        })
        .collect()
}

/// Lets vines wind up their parents.
fn climb(plant: &mut Plant, g: &Generator, stage: &Stage, hosts: &[Host], limits: Limits) {
    let count = Number::of(g, "count");
    let last = Number::of(g, "last");
    let turns = Number::of(g, "turns");
    let radius = Number::of(g, "radius");
    let taper = g.along("radius");
    let lift = g.number("lift");
    let lift_along = g.along("lift");
    let stray = g.number("wander") * FRAC_PI_2;
    let first = g.number("first");
    for host in hosts {
        let family = child(host.key, stage.own);
        let many = (count.at(family, 0.) + 0.5) as usize;
        for i in 0..many {
            if plant.is_full(limits) {
                return;
            }
            let key = child(family, i as u64);
            let last = last.at(key, 0.).clamp(0., 1.);
            let turns = turns.at(key, 0.);
            let from = seat(plant, host, first);
            let radius = radius.at(key, 0.).min(from.radius).max(1e-4);
            let begin = TAU * (i as f32 + share(key, salt("phase"))) / many as f32;
            let n = ((turns.abs() * 14. + stray * 8.) as usize + 16).min(400);
            let place = |i: usize| {
                let t = i as f32 / n as f32;
                let on = seat(plant, host, first + (last - first) * t);
                let around = begin + TAU * turns * t + stray * wander(key, salt("wander"), t * 7.);
                let (sin, cos) = libm::sincosf(around);
                let radius = radius * taper.at(t);
                let out = on.radius + radius * 0.6 + lift * lift_along.at(t);
                let position = on.position + on.rotation * Vec3::new(cos * out, sin * out, 0.);
                (position, radius, on)
            };
            let places: Vec<_> = (0..=n).map(place).collect();
            let mut direction = Vec3::Z;
            let mut rotation = Quat::IDENTITY;
            let mut length = 0.;
            let begins = plant.points.len() as u32;
            for i in 0..=n {
                let along = places[(i + 1).min(n)].0 - places[i.saturating_sub(1)].0;
                let next = along.normalize_or(direction);
                // The shortest turn from one direction to the next does not twist.
                rotation = (Quat::from_rotation_arc(direction, next) * rotation).normalize();
                direction = next;
                let (position, radius, on) = places[i];
                length += position.distance(places[i.saturating_sub(1)].0);
                plant.points.push(Point {
                    position,
                    rotation,
                    radius,
                    ridge: 0.,
                    swing: on.swing,
                });
            }
            plant.parts.push(Part {
                generator: stage.index,
                parent: host.part,
                key,
                place: first,
                phase: host.phase,
                shape: Shape::Branch(Branch {
                    first: begins,
                    count: n as u32 + 1,
                    length: length.max(1e-4),
                    radius,
                    ridges: 0,
                    broken: false,
                }),
            });
        }
    }
}

/// Puts one frond on every parent.
fn unroll(plant: &mut Plant, g: &Generator, stage: &Stage, hosts: &[Host], limits: Limits) {
    let width = Number::of(g, "width");
    let width_share = g.number("width_share");
    let roll = Number::of(g, "roll");
    let (start, end) = (g.number("start"), g.number("end"));
    for host in hosts {
        if plant.is_full(limits) {
            return;
        }
        let key = child(host.key, stage.own);
        // Where the parent itself grows is what its size may depend on.
        let place = (host.part).map_or(0., |p| plant.parts[p as usize].place);
        plant.parts.push(Part {
            generator: stage.index,
            parent: host.part,
            key,
            place: start.min(end),
            phase: host.phase,
            shape: Shape::Frond(Frond {
                range: [start.min(end), start.max(end)],
                width: (width.at(key, place) + width_share * host.length).max(1e-4),
                roll: roll.at(key, 0.).to_radians(),
            }),
        });
    }
}

/// Puts one shell or canopy on every parent, but for those that are left out.
fn cover(plant: &mut Plant, g: &Generator, stage: &Stage, hosts: &[Host], limits: Limits) {
    let end = Number::of(g, "end");
    let knockout = Number::of(g, "knockout");
    let start = g.number("start");
    let size = (g.kind == Kind::Canopy).then(|| Number::of(g, "size"));
    for host in hosts {
        if plant.is_full(limits) {
            return;
        }
        let key = child(host.key, stage.own);
        // Where the parent itself grows is what decides whether it has one.
        let place = (host.part).map_or(0., |p| plant.parts[p as usize].place);
        if share(key, knockout.salt) < knockout.at(key, place) {
            continue;
        }
        let end = end.at(key, 0.).clamp(0., 1.);
        let range = [start.min(end), start.max(end)];
        plant.parts.push(Part {
            generator: stage.index,
            parent: host.part,
            key,
            place: start.min(end),
            phase: host.phase,
            shape: match &size {
                Some(size) => Shape::Canopy(Canopy {
                    range,
                    size: size.at(key, place).max(1e-3),
                }),
                None => Shape::Shell(range),
            },
        });
    }
}

/// Puts a cap on the end of every parent, or of those that broke.
fn close(plant: &mut Plant, g: &Generator, stage: &Stage, hosts: &[Host], limits: Limits) {
    let all = g.choice("ends") == "all";
    for host in hosts {
        if plant.is_full(limits) {
            return;
        }
        let shape = host.part.map(|p| plant.parts[p as usize].shape);
        if !matches!(shape, Some(Shape::Branch(b)) if all || b.broken) {
            continue;
        }
        plant.parts.push(Part {
            generator: stage.index,
            parent: host.part,
            key: child(host.key, stage.own),
            place: 1.,
            phase: host.phase,
            shape: Shape::Cap,
        });
    }
}

/// The settings of a generator that shape its parts.
enum Maker<'a> {
    Branch(Box<BranchMaker<'a>>),
    Leaf(LeafMaker<'a>),
    Blob(BlobMaker<'a>),
    Mark(MarkMaker<'a>),
    Zone(ZoneMaker<'a>),
    Item(ItemMaker<'a>),
}
struct BranchMaker<'a> {
    fade: f32,
    forked: bool,
    angle: Number<'a>,
    length: Number<'a>,
    length_share: f32,
    crown: &'a str,
    gravity: Number<'a>,
    gravity_along: Curve,
    gnarl: Number<'a>,
    gnarl_along: Curve,
    bends: f32,
    curl: Number<'a>,
    curl_along: Curve,
    zigzag: f32,
    broken: Number<'a>,
    broken_at: Number<'a>,
    radius: Number<'a>,
    radius_share: f32,
    taper: Curve,
    flare: f32,
    flare_height: f32,
    ridge: f32,
    ridges: u32,
    swing: f32,
}
struct LeafMaker<'a> {
    angle: Number<'a>,
    size: Number<'a>,
    width: Number<'a>,
    fold: f32,
    droop: Number<'a>,
    sky: f32,
    stalk: f32,
}
struct BlobMaker<'a> {
    angle: Number<'a>,
    size: Number<'a>,
    height: Number<'a>,
    upright: f32,
    sink: f32,
}
struct MarkMaker<'a> {
    size: Number<'a>,
    size_share: f32,
    stretch: Number<'a>,
    roll: Number<'a>,
    hang: f32,
    fin: bool,
}
struct ZoneMaker<'a> {
    angle: Number<'a>,
    upright: f32,
    radius: Number<'a>,
    rise: f32,
    hole: f32,
    dome: f32,
    scatter: f32,
}
struct ItemMaker<'a> {
    angle: Number<'a>,
    size: Number<'a>,
    upright: f32,
    twist: f32,
    sink: f32,
}
impl<'a> Maker<'a> {
    fn new(g: &'a Generator, stage: &Stage) -> Self {
        let angle = Number::of(g, "angle");
        match g.kind {
            Kind::Leaf => Self::Leaf(LeafMaker {
                angle,
                size: Number::of(g, "size"),
                width: Number::of(g, "width"),
                fold: g.number("fold").to_radians(),
                droop: Number::of(g, "droop"),
                sky: g.number("sky"),
                stalk: g.number("stalk"),
            }),
            Kind::Blob => Self::Blob(BlobMaker {
                angle,
                size: Number::of(g, "size"),
                height: Number::of(g, "height"),
                upright: g.number("upright"),
                sink: g.number("sink"),
            }),
            Kind::Mesh => Self::Item(ItemMaker {
                angle: Number::of(g, "angle"),
                size: Number::of(g, "size"),
                upright: g.number("upright"),
                twist: g.number("twist"),
                sink: g.number("sink"),
            }),
            Kind::Zone => Self::Zone(ZoneMaker {
                angle: Number::of(g, "angle"),
                upright: g.number("upright"),
                radius: Number::of(g, "radius"),
                rise: g.number("rise"),
                hole: g.number("hole"),
                dome: g.number("dome"),
                scatter: g.number("scatter"),
            }),
            Kind::Knot | Kind::Fin => Self::Mark(MarkMaker {
                fin: g.kind == Kind::Fin,
                hang: g.number("hang"),
                size: Number::of(g, "size"),
                size_share: g.number("size_share"),
                stretch: Number::of(g, "stretch"),
                roll: Number::of(g, "roll"),
            }),
            _ => Self::Branch(Box::new(BranchMaker {
                fade: stage.fade,
                forked: stage.forked,
                angle,
                length: Number::of(g, "length"),
                length_share: g.number("length_share"),
                crown: g.choice("crown"),
                gravity: Number::of(g, "gravity"),
                gravity_along: g.along("gravity"),
                gnarl: Number::of(g, "gnarl"),
                gnarl_along: g.along("gnarl"),
                bends: g.number("bends"),
                curl: Number::of(g, "curl"),
                curl_along: g.along("curl"),
                zigzag: g.number("zigzag").to_radians(),
                broken: Number::of(g, "broken"),
                broken_at: Number::of(g, "broken_at"),
                radius: Number::of(g, "radius"),
                radius_share: g.number("radius_share"),
                taper: g.along("radius"),
                flare: g.number("flare"),
                flare_height: g.number("flare_height"),
                ridge: g.number("ridges"),
                ridges: g.number("ridge_count") as u32,
                swing: g.number("swing"),
            })),
        }
    }
    fn make(&self, points: &mut Vec<Point>, seat: &Seat, host: &Host) -> Shape {
        match self {
            Self::Branch(maker) => Shape::Branch(maker.make(points, seat, host)),
            Self::Leaf(maker) => Shape::Leaf(maker.make(seat)),
            Self::Blob(maker) => Shape::Blob(maker.make(seat)),
            Self::Item(maker) => Shape::Mesh(maker.make(seat)),
            Self::Zone(maker) => Shape::Zone(maker.make(seat)),
            Self::Mark(maker) if maker.fin => Shape::Fin(maker.make(seat)),
            Self::Mark(maker) => Shape::Knot(maker.make(seat)),
        }
    }
}

/// Turns from the direction of the parent to that of the part.
fn aim(seat: &Seat, angle: &Number<'_>) -> Quat {
    let angle = angle.at(seat.key, seat.within).to_radians();
    seat.on.rotation * Quat::from_rotation_z(seat.around) * Quat::from_rotation_x(angle)
}

/// How long branches are compared to the longest, for the outline of a crown at a height
/// from 0 to 1.
fn crown(name: &str, h: f32) -> f32 {
    let round = |x: f32| (1. - x * x).max(0.).sqrt();
    match name {
        "cone" => 1. - 0.94 * h,
        "dome" => 0.12 + 0.88 * round(h),
        "ball" => 0.15 + 0.85 * round(2. * h - 1.),
        "flame" if h < 0.3 => 0.55 + 1.5 * h,
        "flame" => 0.06 + 0.94 * (1. - h) / 0.7,
        "column" => 0.35,
        "umbrella" => 0.15 + 0.85 * h * h,
        _ => 1.,
    }
}

/// The points of a branch, whatever the quality of its mesh: enough for its bends.
fn steps(length: f32) -> usize {
    ((length.sqrt() * 12.) as usize).clamp(8, 96)
}

impl BranchMaker<'_> {
    /// A branch along a path that was drawn, which has two points or more.
    fn follow(
        &self,
        points: &mut Vec<Point>,
        path: &[(Vec3, f32)],
        roll: f32,
        swing: f32,
    ) -> Branch {
        let first = points.len() as u32;
        let last = path.len() - 1;
        let step = |i: usize| path[i].0.distance(path[i + 1].0);
        let length = (0..last).map(step).sum::<f32>().max(1e-3);
        let radius = path[0].1;
        let slender = (length / radius / 100.).min(1.);
        let own_swing = self.swing * length * slender * slender;
        let mut rotation = Quat::from_rotation_x(-FRAC_PI_2);
        let mut height = 0.;
        for (i, &(position, thick)) in path.iter().enumerate() {
            let ahead = path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0;
            let direction = rotation * Vec3::Z;
            let turn = Quat::from_rotation_arc(direction, ahead.normalize_or(direction));
            rotation = (turn * rotation).normalize();
            let foot = libm::expf(-height / self.flare_height);
            let own = height / length;
            points.push(Point {
                position,
                rotation: if roll == 0. {
                    rotation
                } else {
                    rotation * Quat::from_rotation_z(roll)
                },
                radius: thick + radius * self.flare * foot,
                ridge: self.ridge * foot.sqrt(),
                swing: swing + own_swing * own * own,
            });
            if i < last {
                height += step(i);
            }
        }
        Branch {
            first,
            count: path.len() as u32,
            length,
            radius,
            ridges: self.ridges,
            broken: false,
        }
    }
    fn make(&self, points: &mut Vec<Point>, seat: &Seat, host: &Host) -> Branch {
        let (key, within) = (seat.key, seat.within);
        let full = (self.length.at(key, within) * self.fade + self.length_share * host.length)
            * crown(self.crown, within);
        let broken = share(key, self.broken.salt) < self.broken.at(key, within);
        let end = if broken {
            self.broken_at.at(key, within).clamp(0.02, 1.)
        } else {
            1.
        };
        let length = (full * end).max(1e-3);
        let of_parent = if seat.on.radius.is_finite() {
            self.radius_share * seat.on.radius
        } else {
            0.
        };
        let radius = (self.radius.at(key, within) * self.fade + of_parent)
            .min(seat.on.radius)
            .max(1e-4);
        let gravity = self.gravity.at(key, within);
        let gnarl = self.gnarl.at(key, within).to_radians();
        let curl = self.curl.at(key, within).to_radians();
        // Thin branches bend, thick ones hardly do.
        let slender = (length / radius / 100.).min(1.);
        let swing = self.swing * length * slender * slender;
        let n = steps(length).max((curl.abs() * 4.) as usize).min(160);
        let first = points.len() as u32;
        let mut rotation = aim(seat, &self.angle) * Quat::from_rotation_y(-0.5 * self.zigzag);
        let mut position = seat.on.position;
        let step = length / n as f32;
        for i in 0..=n {
            // Broken branches have the shape of whole ones, up to where they end.
            let own = i as f32 / n as f32;
            let t = own * end;
            let height = own * length;
            let foot = libm::expf(-height / self.flare_height);
            let mut taper = self.taper.at(t);
            if self.forked {
                taper = taper.max(1. - 0.4 * t);
            }
            points.push(Point {
                position,
                rotation,
                radius: radius * (taper + self.flare * foot),
                // It fades more slowly than the flare.
                ridge: self.ridge * foot.sqrt(),
                swing: seat.on.swing + swing * own * own,
            });
            if i == n {
                break;
            }
            let direction = rotation * Vec3::Z;
            let share = end / n as f32;
            // The cross product is longest where the branch is level, as is the lever.
            let bend =
                direction.cross(-Vec3::Y) * (gravity * self.gravity_along.at(t) * PI * share);
            let sway = gnarl * self.gnarl_along.at(t) * 2. * self.bends * share;
            let x = t * self.bends;
            let bud = ((t + share) * self.bends) as u32;
            let mut turn = Vec3::new(
                wander(key, salt("gnarl x"), x) * sway + curl * self.curl_along.at(t) * share,
                wander(key, salt("gnarl y"), x) * sway,
                0.,
            );
            if bud != x as u32 {
                turn.y += if bud % 2 == 1 {
                    self.zigzag
                } else {
                    -self.zigzag
                };
            }
            // All turn around axes at a right angle to the branch, so it does not twist.
            let turn = Quat::from_scaled_axis(bend + rotation * turn);
            rotation = (turn * rotation).normalize();
            position += rotation * Vec3::Z * step;
        }
        Branch {
            first,
            count: n as u32 + 1,
            length,
            radius,
            ridges: self.ridges,
            broken,
        }
    }
}

impl LeafMaker<'_> {
    fn make(&self, seat: &Seat) -> Leaf {
        let (key, within) = (seat.key, seat.within);
        let length = self.size.at(key, within).max(1e-4);
        let width = length * self.width.at(key, within);
        let rotation = aim(seat, &self.angle);
        let direction = rotation * Vec3::Z;
        let branch = seat.on.rotation * Vec3::Z;
        // Away from the middle of the branch, or along it for a leaf at its tip.
        let away = (direction - branch * direction.dot(branch)).normalize_or(direction);
        // Zones are flat, and have no bark to stand on.
        let bark = if seat.on.radius.is_finite() {
            seat.on.radius
        } else {
            0.
        };
        // The upper side is towards the tip of the branch, and turns to the sky.
        let grown = (branch - direction * branch.dot(direction)).normalize_or(rotation * Vec3::Y);
        let sky = Vec3::Y - direction * direction.y;
        let up = (grown * (1. - self.sky) + sky.normalize_or(grown) * self.sky).normalize_or(grown);
        let side = up.cross(direction);
        Leaf {
            position: seat.on.position + away * bark + direction * (self.stalk * length),
            rotation: Quat::from_mat3(&glam::Mat3::from_cols(side, up, direction)).normalize(),
            size: Vec2::new(width, length),
            fold: self.fold,
            droop: self.droop.at(key, within).to_radians(),
            swing: seat.on.swing,
        }
    }
}

impl BlobMaker<'_> {
    fn make(&self, seat: &Seat) -> Blob {
        let (key, within) = (seat.key, seat.within);
        let width = self.size.at(key, within).max(1e-4);
        let height = width * self.height.at(key, within).max(0.01);
        let direction = aim(seat, &self.angle) * Vec3::Z;
        let up = direction.lerp(Vec3::Y, self.upright).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_z(share(key, salt("turn")) * TAU);
        Blob {
            position: seat.on.position + up * (height * (0.5 - self.sink)),
            rotation: (Quat::from_rotation_arc(Vec3::Z, up) * turn).normalize(),
            size: Vec3::new(width, width, height),
            swing: seat.on.swing,
        }
    }
}

/// How far out from the middle of its parent something starts that is on the bark when it looks
/// sideways, and on the tip when it looks along.
fn bark(seat: &Seat, angle: &Number<'_>) -> f32 {
    if seat.on.radius.is_finite() {
        let angle = angle.at(seat.key, seat.within).to_radians();
        seat.on.radius * libm::fabsf(libm::sinf(angle))
    } else {
        0.
    }
}

impl ItemMaker<'_> {
    fn make(&self, seat: &Seat) -> Item {
        let rotation = aim(seat, &self.angle);
        let direction = rotation * Vec3::Z;
        let up = direction.lerp(Vec3::Y, self.upright).normalize_or(Vec3::Y);
        let size = self.size.at(seat.key, seat.within).max(1e-4);
        let turn = self.twist * PI * signed(seat.key, salt("twist"));
        Item {
            position: seat.on.position + direction * bark(seat, &self.angle)
                - up * (self.sink * size),
            rotation: (Quat::from_rotation_arc(direction, up)
                * rotation
                * Quat::from_rotation_z(turn))
            .normalize(),
            size,
            swing: seat.on.swing,
        }
    }
}

impl ZoneMaker<'_> {
    fn make(&self, seat: &Seat) -> Zone {
        let rotation = aim(seat, &self.angle);
        let direction = rotation * Vec3::Z;
        let up = direction.lerp(Vec3::Y, self.upright).normalize_or(Vec3::Y);
        Zone {
            position: seat.on.position + direction * bark(seat, &self.angle) + up * self.rise,
            rotation: (Quat::from_rotation_arc(direction, up) * rotation).normalize(),
            radius: self.radius.at(seat.key, seat.within).max(1e-4),
            hole: self.hole,
            dome: self.dome,
            scatter: self.scatter,
            swing: seat.on.swing,
        }
    }
}

impl MarkMaker<'_> {
    fn make(&self, seat: &Seat) -> Mark {
        let (key, within) = (seat.key, seat.within);
        let width = self.size.at(key, within) + self.size_share * seat.on.radius;
        // Not wider than the branch, or it would reach around it.
        let width = width.clamp(1e-4, seat.on.radius.max(1e-4) * 2.);
        Mark {
            around: seat.around,
            size: Vec2::new(width, width * self.stretch.at(key, within).max(0.05)),
            roll: self.roll.at(key, within).to_radians()
                + if share(key, salt("hang")) < self.hang {
                    PI
                } else {
                    0.
                },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_model::examples::EXAMPLES;
    use tree_model::properties::{Holds, OF_THE_SEASON, OF_THE_SURFACE, properties};
    use tree_model::{GeneratorId, Limb, Setting, Value};

    fn plant(model: &Model) -> Plant {
        grow(model, Limits::default())
    }

    /// A trunk with twigs that have leaves, in which every property has something to act on.
    fn example() -> (Model, [GeneratorId; 3]) {
        let mut m = Model::new("Test");
        let trunk = m.add(Kind::Branch, "Trunk", m.root()).unwrap();
        m.generator_mut(trunk).unwrap().set_number("radius", 0.3);
        m.generator_mut(trunk).unwrap().set_number("length", 6.);
        let twig = m.add(Kind::Branch, "Twigs", trunk).unwrap();
        m.generator_mut(twig).unwrap().set_number("count", 9.);
        let leaf = m.add(Kind::Leaf, "Leaves", twig).unwrap();
        m.generator_mut(leaf).unwrap().set_number("count", 7.);
        (m, [trunk, twig, leaf])
    }

    #[test]
    fn parts_stand_on_their_parents() {
        let (m, _) = example();
        let p = plant(&m);
        assert_eq!(p.parts.len(), 1 + 9 + 63);
        for part in &p.parts {
            let Some(parent) = part.parent else { continue };
            let parent = &p.parts[parent as usize];
            assert_eq!(parent.generator + 1, part.generator);
            let (at, slack) = match part.shape {
                Shape::Branch(_) => (p.spine(part)[0].position, 1e-3),
                Shape::Leaf(l) => (l.position, 0.2),
                _ => unreachable!(),
            };
            let spine = p.spine(parent);
            let gap = |q: &Point| q.position.distance(at) - q.radius;
            let near = spine.iter().map(gap).fold(f32::INFINITY, f32::min);
            assert!(near < slack + 0.15, "{near}");
        }
    }

    #[test]
    fn branches_have_their_length_and_do_not_twist() {
        let (m, _) = example();
        let p = plant(&m);
        for part in &p.parts {
            let Shape::Branch(b) = part.shape else {
                continue;
            };
            let spine = p.spine(part);
            let sum: f32 = spine
                .windows(2)
                .map(|w| w[0].position.distance(w[1].position))
                .sum();
            assert!((sum - b.length).abs() < 1e-3 * b.length);
            for w in spine.windows(2) {
                let turn = w[1].rotation * w[0].rotation.inverse();
                let (axis, angle) = turn.to_axis_angle();
                let twist = angle * axis.dot(w[0].rotation * Vec3::Z);
                assert!(twist.abs() < 1e-3, "{twist}");
            }
        }
    }

    #[test]
    fn drawn_limbs_go_where_they_were_drawn() {
        let (mut m, [trunk, twig, _]) = example();
        let points = vec![[0., 2., 0., 0.2], [1., 3., 0.5, 0.15], [3., 3.2, 0., 0.02]];
        let on = vec![[1., 3., 0.5, 0.1], [1.2, 4., 1., 0.05]];
        m.generator_mut(twig).unwrap().drawn = vec![
            Limb {
                on: None,
                number: None,
                roll: 0.,
                points: points.clone(),
            },
            Limb {
                on: Some(0),
                number: None,
                roll: 0.,
                points: on,
            },
        ];
        let p = plant(&m);
        let twigs: Vec<usize> = (0..p.parts.len())
            .filter(|&i| p.parts[i].generator == 2)
            .collect();
        assert_eq!(twigs.len(), 2);
        assert_eq!(p.parts[twigs[0]].parent, Some(0));
        assert_eq!(p.parts[twigs[1]].parent, Some(twigs[0] as u32));
        let spine = p.spine(&p.parts[twigs[0]]);
        for [x, y, z, r] in points {
            let near = |q: &&Point| q.position.distance(Vec3::new(x, y, z)) < 0.1;
            let q = spine.iter().find(near).expect("it passes here");
            assert!((q.radius - r).abs() < 0.03);
        }
        // Leaves grow on them as on any other.
        assert_eq!(p.parts.len(), 1 + 2 + 14);
        // On the ground too.
        m.generator_mut(trunk).unwrap().drawn = vec![Limb {
            on: None,
            number: None,
            roll: 0.,
            points: vec![[0., 0., 0., 0.3], [0.5, 5., 0., 0.1]],
        }];
        let p = plant(&m);
        let tip = p.spine(&p.parts[0]).last().unwrap().position;
        assert!(tip.distance(Vec3::new(0.5, 5., 0.)) < 1e-3);
    }

    /// A limb that was drawn from the edge of a trunk on begins inside of it.
    #[test]
    fn drawn_limbs_begin_inside_their_parent() {
        let (mut m, [_, twig, _]) = example();
        let bare = plant(&m);
        let spine = bare.spine(&bare.parts[0]);
        let on = spine[spine.len() / 2];
        let radius = on.radius;
        let level = on.rotation * Vec3::X;
        for (from, moves) in [(1.1, true), (0.1, false), (9., false)] {
            let start = on.position + level * from * radius;
            let end = start + level * 2.;
            let point = |p: Vec3, r: f32| [p.x, p.y, p.z, r];
            m.generator_mut(twig).unwrap().drawn = vec![Limb {
                on: None,
                number: None,
                roll: 0.,
                points: vec![point(start, 0.05), point(end, 0.02)],
            }];
            let p = plant(&m);
            let limb = p.parts.iter().find(|p| p.generator == 2).unwrap();
            let spine = p.spine(limb);
            let gap = spine[0].position.distance(start);
            assert_eq!(gap > 0.3 * radius, moves, "{from}: {gap}");
            let tip = spine.last().unwrap().position;
            assert!(tip.distance(end) < 1e-3);
        }
    }

    /// Some of everything, in which every property has something to act on.
    fn zoo() -> Model {
        let (mut m, [trunk, twig, _]) = example();
        for (kind, on, count) in [
            (Kind::Vine, trunk, 2.),
            (Kind::Frond, twig, 0.),
            (Kind::Blob, twig, 3.),
            (Kind::Cap, trunk, 0.),
            (Kind::Knot, trunk, 4.),
            (Kind::Fin, trunk, 4.),
            (Kind::Shell, twig, 0.),
            (Kind::Canopy, twig, 0.),
            (Kind::Zone, twig, 3.),
            (Kind::Mesh, twig, 3.),
        ] {
            let id = m.add(kind, kind.name(), on).unwrap();
            m.generator_mut(id).unwrap().set_number("count", count);
            // A blob that stands straight does not show where its branch points.
            m.generator_mut(id).unwrap().set_number("upright", 0.5);
        }
        m
    }

    /// A setting that does nothing is worse than none. `tree-mesh` tests the others.
    #[test]
    fn every_setting_of_the_skeleton_changes_it() {
        // These need another setting before they can show.
        const NEEDS: [(&str, &str, f32); 5] = [
            ("flare_height", "flare", 1.),
            ("ridge_count", "ridges", 0.5),
            ("broken_at", "broken", 1.),
            ("shrink", "repeat", 1.),
            ("ground", "", 0.),
        ];
        let base = zoo();
        for id in base.generators().iter().map(|g| g.id) {
            let g = base.generator(id).unwrap();
            // Stems on the ground have no parent to take a share or a place of.
            if g.parent == Some(base.root()) {
                continue;
            }
            let kind = g.kind;
            let of_it = |key| !OF_THE_SURFACE.contains(&key) && !OF_THE_SEASON.contains(&key);
            for p in properties(kind).filter(|p| of_it(p.key)) {
                if kind == Kind::Frond && p.key == "fold" {
                    continue;
                }
                let mut m = base.clone();
                let trunk = m.generators()[1].id;
                m.generator_mut(trunk).unwrap().set_number("count", 3.);
                let g = m.generator_mut(id).unwrap();
                if let Some((key, choices)) = p.only {
                    g.set_choice(key, choices[0]);
                }
                if let Some((_, key, value)) = NEEDS.iter().find(|n| n.0 == p.key) {
                    g.set_number(key, *value);
                }
                let before = plant(&m);
                let try_with = |what: &str, change: &dyn Fn(&mut Setting)| {
                    let mut m = m.clone();
                    m.generator_mut(id).unwrap().change(p.key, change);
                    let same = plant(&m) == before;
                    assert!(!same, "{what} of {} on {kind:?} does nothing", p.key);
                };
                match p.holds {
                    Holds::Number { range, .. } => {
                        // Below what it is, unless that is the least.
                        let now = m.generator(id).unwrap().number(p.key);
                        let other = if now > range.0 && now != 0. {
                            ((now + range.0) / 2.).floor().max(range.0)
                        } else {
                            (range.1 * 0.6).ceil().min(range.1)
                        };
                        try_with("value", &|s| s.value = Some(Value::Number(other)));
                    }
                    Holds::Choice(names) => {
                        try_with("choice", &|s| s.value = Some(Value::Text(names[1].into())));
                    }
                    Holds::Color(_) => unreachable!("colours are of the surface"),
                }
                let zero = matches!(p.holds, Holds::Number { default: 0., .. });
                if p.varies && !zero {
                    try_with("variance", &|s| s.variance = Some(0.9));
                }
                if p.across && !zero {
                    try_with("curve across", &|s| s.across = Some(Curve::flat(0.4)));
                }
                if p.along.is_some() && !zero && kind != Kind::Frond {
                    try_with("curve along", &|s| s.along = Some(Curve::flat(0.4)));
                }
            }
        }
    }

    #[test]
    fn forks_carry_themselves() {
        let mut m = Model::new("Fork");
        let trunk = m.add(Kind::Branch, "Trunk", m.root()).unwrap();
        m.generator_mut(trunk).unwrap().set_number("radius", 0.2);
        let fork = m.add(Kind::Branch, "Fork", trunk).unwrap();
        let g = m.generator_mut(fork).unwrap();
        g.set_choice("mode", "tip");
        for (key, value) in [
            ("count", 2.),
            ("repeat", 3.),
            ("radius", 0.),
            ("radius_share", 0.7),
        ] {
            g.set_number(key, value);
        }
        let p = plant(&m);
        assert_eq!(p.parts.len(), 1 + 2 + 4 + 8 + 16);
        for part in &p.parts[1..] {
            let parent = &p.parts[part.parent.unwrap() as usize];
            let end = p.spine(parent).last().unwrap();
            assert!(p.spine(part)[0].position.distance(end.position) < 1e-4);
            let Shape::Branch(b) = part.shape else {
                panic!()
            };
            assert!((b.radius - end.radius * 0.7).abs() < 1e-4 && b.radius > 0.005);
        }
    }

    #[test]
    fn vines_lie_on_the_bark() {
        let m = zoo();
        let p = plant(&m);
        let vines = p
            .parts
            .iter()
            .filter(|p| m.generators()[p.generator as usize].kind == Kind::Vine);
        for vine in vines.clone() {
            let trunk = p.spine(&p.parts[vine.parent.unwrap() as usize]);
            for at in p.spine(vine) {
                let near = trunk
                    .iter()
                    .map(|q| (q.position.distance(at.position), q.radius))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .unwrap();
                assert!(near.0 > near.1 * 0.7 && near.0 < near.1 + 0.12, "{near:?}");
            }
        }
        assert_eq!(vines.count(), 2);
    }

    /// Where a part is attached it moves as its parent does, or the plant would come apart.
    #[test]
    fn wind_keeps_parts_together() {
        each_example(|example| {
            let p = plant(&(example.model)());
            for part in &p.parts {
                let Some(parent) = part.parent.map(|i| &p.parts[i as usize]) else {
                    continue;
                };
                // How far the parent moves there, and how thick it is.
                let (moves, radius) = match parent.shape {
                    Shape::Zone(z) => (z.swing, z.radius),
                    _ => {
                        let on = p.sample(parent, part.place).unwrap();
                        (on.swing, on.radius)
                    }
                };
                let swing = match part.shape {
                    Shape::Branch(_) => p.spine(part)[0].swing,
                    Shape::Leaf(l) => l.swing,
                    Shape::Blob(b) => b.swing,
                    Shape::Mesh(m) => m.swing,
                    Shape::Zone(z) => z.swing,
                    // The mesh takes theirs from the bark that they sit on.
                    _ => continue,
                };
                let gap = if part.phase == parent.phase {
                    (swing - moves).abs()
                } else {
                    moves
                };
                assert!(
                    gap <= (radius * 0.5).min(0.02) + 1e-6,
                    "{}: {gap}",
                    example.name
                );
            }
        });
    }
    /// Checks all examples, a few at the same time.
    fn each_example(check: impl Fn(&tree_model::examples::Example) + Sync) {
        // Whoever is done takes the next one, as some take far longer than others.
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    while let Some(e) =
                        EXAMPLES.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                    {
                        check(e);
                    }
                });
            }
        });
    }

    /// At every age and in every season there is a plant, and the settings for seasons change
    /// the one they are for.
    #[test]
    fn plants_grow_at_every_time_of_life() {
        use tree_model::life::{STAGES, Season};
        each_example(|e| {
            let mut m = (e.model)();
            let made = plant(&m).parts.len();
            for (i, stage) in STAGES.iter().enumerate() {
                m.life.age = stage.age;
                m.life.health = stage.health;
                m.life.season = Season::ALL[i % 5];
                m.life.snow = if i % 5 == 4 { 1. } else { 0. };
                let p = grow(&m, Limits::default());
                let count = p.parts.len();
                assert!(count > 0 && !p.cut, "{} {}", e.name, stage.name);
                assert!(count < made * 4 + 200, "{} {}: {count}", e.name, stage.name);
            }
        });
        for (key, season, value) in [
            ("autumn", Season::Autumn, "#123456"),
            ("summer", Season::Summer, "#123456"),
            ("cycle", Season::Winter, "evergreen"),
        ] {
            let mut m = (EXAMPLES
                .iter()
                .find(|e| e.name == "Red maple")
                .unwrap()
                .model)();
            m.life.season = season;
            let before = m.lived().into_owned();
            let leaf = m
                .generators()
                .iter()
                .find(|g| g.kind == Kind::Leaf)
                .unwrap()
                .id;
            m.generator_mut(leaf).unwrap().set_choice(key, value);
            assert!(*m.lived() != before, "{key} does nothing");
        }
    }

    /// Editing one thing leaves everything else where it was.
    #[test]
    fn chance_is_looked_up() {
        let (base, [trunk, twig, leaf]) = example();
        let mut m = base.clone();
        for id in [trunk, twig] {
            m.generator_mut(id)
                .unwrap()
                .change("length", |s| s.variance = Some(0.5));
        }
        let before = plant(&m);
        // More leaves and thinner twigs do not move a single twig.
        m.generator_mut(leaf).unwrap().set_number("count", 30.);
        m.generator_mut(twig).unwrap().set_number("radius", 0.01);
        let after = plant(&m);
        for (a, b) in before.parts[..10].iter().zip(&after.parts[..10]) {
            assert_eq!(a.key, b.key);
            for (a, b) in before.spine(a).iter().zip(after.spine(b)) {
                assert_eq!(a.position, b.position);
            }
        }
        // Another seed for the twigs leaves the trunk alone.
        m.generator_mut(twig).unwrap().seed += 1;
        let seeded = plant(&m);
        assert_eq!(seeded.spine(&seeded.parts[0]), after.spine(&after.parts[0]));
        assert_ne!(seeded.spine(&seeded.parts[1]), after.spine(&after.parts[1]));
        m.seed += 1;
        assert_ne!(plant(&m).points[5], seeded.points[5]);
    }

    #[test]
    fn references_repeat_a_part_with_all_that_is_on_it() {
        let (mut m, [_, twig, leaf]) = example();
        let other = m.add(Kind::Branch, "Other", m.root()).unwrap();
        let before = plant(&m);
        let again = m.add(Kind::Reference, "", other).unwrap();
        m.refer(again, Some(twig)).unwrap();
        let both = plant(&m);
        let place = |id| m.generators().iter().position(|g| g.id == id).unwrap() as u32;
        let count = |p: &Plant, id| p.parts.iter().filter(|x| x.generator == place(id)).count();
        for id in [twig, leaf] {
            assert_eq!(count(&both, id), 2 * count(&before, id));
        }
        // What was there stays, and the others are not the same ones.
        assert_eq!(both.parts[..before.parts.len()], before.parts);
        let keys: std::collections::BTreeSet<_> = both.parts.iter().map(|p| p.key).collect();
        assert_eq!(keys.len(), both.parts.len());
    }

    /// Thirty references, each to something with two more, would be a billion.
    #[test]
    fn references_cannot_run_away() {
        let mut m = Model::new("");
        let mut next = m.add(Kind::Branch, "", m.root()).unwrap();
        for _ in 0..30 {
            let on = m.add(Kind::Branch, "", m.root()).unwrap();
            for _ in 0..2 {
                let r = m.add(Kind::Reference, "", on).unwrap();
                m.refer(r, Some(next)).unwrap();
            }
            next = on;
        }
        let p = plant(&m);
        assert!(p.cut && p.parts.len() <= MOST_JOBS);
    }

    #[test]
    fn zones_are_filled_evenly_within_their_rim() {
        let mut m = Model::new("");
        let zone = m.add(Kind::Zone, "", m.root()).unwrap();
        let g = m.generator_mut(zone).unwrap();
        g.set_number("radius", 2.);
        g.set_number("hole", 0.5);
        let leaf = m.add(Kind::Leaf, "", zone).unwrap();
        let g = m.generator_mut(leaf).unwrap();
        g.set_choice("mode", "interval");
        g.set_number("interval", 0.05);
        for scatter in [0., 0.5, 1.] {
            m.generator_mut(zone)
                .unwrap()
                .set_number("scatter", scatter);
            let p = plant(&m);
            let r: Vec<f32> = (p.parts.iter())
                .filter_map(|p| match p.shape {
                    Shape::Leaf(l) => Some(Vec2::new(l.position.x, l.position.z).length()),
                    _ => None,
                })
                .collect();
            // The area of the ring for 5 by 5 cm each.
            let wanted = PI * (4. - 1.) / 0.0025;
            assert!((r.len() as f32 / wanted - 1.).abs() < 0.01, "{}", r.len());
            assert!(r.iter().all(|r| (0.99..=2.01).contains(r)), "{scatter}");
            // Half of the area is within this.
            let inner = r.iter().filter(|r| **r < 2.5_f32.sqrt()).count() as f32;
            assert!((inner / r.len() as f32 - 0.5).abs() < 0.03, "{scatter}");
        }
    }

    #[test]
    fn hidden_parts_take_theirs_with_them() {
        let (mut m, [_, twig, _]) = example();
        m.generator_mut(twig).unwrap().hidden = true;
        assert_eq!(plant(&m).parts.len(), 1);
    }

    #[test]
    fn limits_hold() {
        let (mut m, [_, twig, leaf]) = example();
        for id in [twig, leaf] {
            m.generator_mut(id).unwrap().set_number("count", 500.);
        }
        let limits = Limits {
            parts: 5_000,
            points: 100_000,
        };
        let p = grow(&m, limits);
        assert!(p.cut && p.parts.len() == 5_000);
        // Also with the widest range of everything at once.
        for lowest in [true, false] {
            let mut m = m.clone();
            for id in [twig, leaf] {
                let g = m.generator_mut(id).unwrap();
                for p in properties(g.kind) {
                    if let Holds::Number { range, .. } = p.holds {
                        g.set_number(p.key, if lowest { range.0 } else { range.1 });
                    }
                }
                g.set_choice("mode", "interval");
            }
            let p = grow(&m, limits);
            assert!(
                p.points
                    .iter()
                    .all(|p| p.position.is_finite() && p.rotation.is_normalized())
            );
        }
    }

    /// The same numbers on every system. If growing changes on purpose, saved plants change
    /// too: say so in `docs/decisions.md` and put the new numbers here.
    #[test]
    fn plants_are_the_same_on_every_system() {
        let print = |p: &Plant| {
            let mut hash = 0u64;
            let mut add = |v: f32| hash = child(hash, u64::from(v.to_bits()));
            for p in &p.points {
                p.position.to_array().into_iter().for_each(&mut add);
                p.rotation.to_array().into_iter().for_each(&mut add);
                add(p.radius);
            }
            for part in &p.parts {
                let (position, rotation) = match part.shape {
                    Shape::Leaf(l) => (l.position, l.rotation),
                    Shape::Blob(b) => (b.position, b.rotation),
                    Shape::Mesh(m) => (m.position, m.rotation),
                    Shape::Zone(z) => (z.position, z.rotation),
                    Shape::Knot(m) | Shape::Fin(m) => {
                        let all = [m.around, m.size.x, m.size.y, m.roll, part.place];
                        all.into_iter().for_each(&mut add);
                        continue;
                    }
                    Shape::Shell(range) => {
                        range.into_iter().for_each(&mut add);
                        continue;
                    }
                    Shape::Canopy(c) => {
                        [c.range[0], c.range[1], c.size]
                            .into_iter()
                            .for_each(&mut add);
                        continue;
                    }
                    // These have nothing but their parent.
                    Shape::Branch(_) | Shape::Frond(_) | Shape::Cap => continue,
                };
                position.to_array().into_iter().for_each(&mut add);
                rotation.to_array().into_iter().for_each(&mut add);
            }
            hash
        };
        let prints: Vec<_> = EXAMPLES
            .iter()
            .map(|e| (e.name, print(&plant(&(e.model)()))))
            .collect();
        assert_eq!(prints, PRINTS);
    }
    const PRINTS: [(&str, u64); 49] = [
        ("Oak", 13147588050468060189),
        ("Birch", 12049565100706042231),
        ("Spruce", 15358357757293377578),
        ("Shrub", 8169412398350849167),
        ("Palm", 5485258749926557531),
        ("Grass", 7315161235383761176),
        ("Ivy trunk", 9732858639643036581),
        ("Low-poly tree", 7083633704951937764),
        ("Chunky tree", 10410616893572304581),
        ("Block oak", 18264466842611860907),
        ("Toy pine", 13670890498431662896),
        ("Game maple", 14081707528730243635),
        ("Old stump", 12307603017096573960),
        ("Sunflower", 4176607306172901567),
        ("Sakura", 5114639147698229644),
        ("Pine", 4109204224242773533),
        ("Red maple", 15454126746872985302),
        ("Golden ash", 12203693549676335961),
        ("Beech", 7535703770740633986),
        ("Linden", 1515061148532278838),
        ("Poplar", 17287284567570515953),
        ("Weeping willow", 3242080033342684029),
        ("Acacia", 1903116344879454094),
        ("Olive", 18212779163363543408),
        ("Apple tree", 7092023928224032582),
        ("Blue spruce", 5604732689383095802),
        ("Fir", 17060084237980992908),
        ("Larch", 8861323036874222888),
        ("Cypress", 9942089636072621176),
        ("Banana plant", 17572253127734419483),
        ("Bamboo", 7064493069092502762),
        ("Cactus", 9974615587311243436),
        ("Agave", 920342300214379963),
        ("Boxwood", 6369994323311658546),
        ("Hydrangea", 17472436895597915248),
        ("Rose bush", 1767867512385365266),
        ("Berry bush", 13014907747901459654),
        ("Juniper", 3460495679884041254),
        ("Lavender", 318892297141121568),
        ("Fern", 11095501492254815764),
        ("Meadow grass", 459261519461579183),
        ("Wheat", 13085726745447901515),
        ("Reeds", 9076126998384924484),
        ("Pampas grass", 17957243237608305129),
        ("Daisies", 18169761484919887353),
        ("Poppies", 12196812647675332045),
        ("Tulips", 2483288916122421676),
        ("Cornflowers", 14057826471402857027),
        ("Foxglove", 12242536639069434080),
    ];

    /// A brush thins and thickens, and its dabs move with the wood that they are on.
    #[test]
    fn brushed_places_have_more_or_fewer_parts() {
        let of = |e: &&tree_model::examples::Example| e.name == "Sakura";
        let mut m = (tree_model::examples::EXAMPLES
            .iter()
            .find(of)
            .unwrap()
            .model)();
        let place = |name| m.generators().iter().position(|g| g.name == name).unwrap();
        let (limbs, twigs) = (place("Limbs"), place("Twigs"));
        let [limb_id, twig_id] = [limbs, twigs].map(|i| m.generators()[i].id);
        let plain = grow(&m, Limits::default());
        let keys = |p: &Plant| -> BTreeMap<u64, Vec3> {
            let all = p.parts.iter().filter(|p| p.generator == twigs as u32);
            all.map(|b| (b.key, p.spine(b)[0].position)).collect()
        };
        let old = keys(&plain);
        let limb = plain.parts.iter().find(|p| p.generator == limbs as u32);
        let limb = *limb.unwrap();
        let touch = |amount| Touch {
            on: Some(limb.key),
            place: 0.8,
            at: [0.; 3],
            radius: 1.,
            effect: Effect::Density,
            amount,
        };
        let middle = |p: &Plant| {
            let limb = p.parts.iter().find(|p| p.key == limb.key).unwrap();
            p.sample(limb, 0.8).unwrap().position
        };
        let inside = |p: &Plant, all: &BTreeMap<u64, Vec3>| {
            let all = all.values();
            all.filter(|q| q.distance(middle(p)) < 0.5).count()
        };
        let there = inside(&plain, &old);
        assert!(there > 5, "{there}");

        m.generator_mut(twig_id).unwrap().brushed = vec![touch(-1.)];
        let thin = grow(&m, Limits::default());
        let new = keys(&thin);
        assert_eq!(inside(&thin, &new), 0);
        assert!(new.iter().all(|(k, p)| old[k] == *p), "others stay");
        for (k, p) in &old {
            assert!(new.contains_key(k) || p.distance(middle(&plain)) < 1.);
        }
        // Where the limb goes, there it stays bare.
        let mut bent = m.clone();
        let mut points = bent.generator(limb_id).unwrap().drawn[0].points.clone();
        for p in &mut points[1..] {
            p[1] += 1.;
        }
        crate::trace::bend(&mut bent, limb_id, 0, points);
        let bent = grow(&bent, Limits::default());
        assert!(middle(&bent).distance(middle(&plain)) > 0.5);
        let limb_twigs = keys(&bent);
        assert!(inside(&bent, &limb_twigs) <= 1);

        m.generator_mut(twig_id).unwrap().brushed = vec![touch(1.)];
        let thick = grow(&m, Limits::default());
        let new = keys(&thick);
        assert!(old.iter().all(|(k, p)| new.get(k) == Some(p)));
        let more = inside(&thick, &new);
        assert!(
            (there * 3 / 2..=there * 3).contains(&more),
            "{there} {more}"
        );
        assert_eq!(Model::from_json(&m.to_json()).unwrap(), m);
        // Without its branch, it does nothing.
        let gone = Touch {
            on: Some(1),
            ..touch(-1.)
        };
        m.generator_mut(twig_id).unwrap().brushed = vec![gone];
        assert_eq!(grow(&m, Limits::default()), plain);
    }

    #[test]
    fn brushed_places_have_other_colours_sizes_and_ways() {
        let of = |e: &&tree_model::examples::Example| e.name == "Sakura";
        let m = (tree_model::examples::EXAMPLES
            .iter()
            .find(of)
            .unwrap()
            .model)();
        let place = |name| m.generators().iter().position(|g| g.name == name).unwrap();
        let (limbs, twigs, blossoms) = (place("Limbs"), place("Twigs"), place("Blossoms"));
        let ids = [twigs, blossoms].map(|i| m.generators()[i].id);
        let plain = grow(&m, Limits::default());
        assert!(plain.stains.is_empty());
        let limb = plain.parts.iter().find(|p| p.generator == limbs as u32);
        let limb = *limb.unwrap();
        let on = plain.sample(&limb, 0.8).unwrap();
        let brush = |id, effect, amount| {
            let mut m = m.clone();
            m.generator_mut(id).unwrap().brushed = vec![Touch {
                on: Some(limb.key),
                place: 0.8,
                at: [0.; 3],
                radius: 1.,
                effect,
                amount,
            }];
            grow(&m, Limits::default())
        };
        let start = |i: usize| match plain.parts[i].shape {
            Shape::Branch(b) => plain.points[b.first as usize].position,
            Shape::Leaf(l) => l.position,
            _ => Vec3::INFINITY,
        };
        let of = |generator: usize| {
            let parts = plain.parts.iter().enumerate();
            parts.filter(move |(_, p)| p.generator == generator as u32)
        };

        let yellow = [240, 200, 60];
        let new = brush(ids[1], Effect::Color(yellow), 1.);
        assert_eq!(new.parts, plain.parts, "only colours");
        for (i, _) in of(blossoms) {
            let gap = start(i).distance(on.position);
            match new.stains.get(&(i as u32)) {
                Some(stain) => assert!(stain[..3] == yellow && gap < 1.1),
                None => assert!(gap > 0.9, "{gap}"),
            }
        }
        assert!(brush(ids[1], Effect::Color(yellow), -1.).stains.is_empty());

        let new = brush(ids[0], Effect::Size, 1.);
        // Up is where it is combed to, whatever way the limb has.
        let up = (on.rotation.conjugate() * Vec3::Y).to_array();
        let combed = brush(ids[0], Effect::Comb(up), 1.);
        let mut seen = 0;
        for (i, part) in of(twigs) {
            let gap = start(i).distance(on.position);
            let length = |p: &Plant| match p.parts[i].shape {
                Shape::Branch(b) => b.length,
                _ => 0.,
            };
            let way = |p: &Plant| {
                let spine = p.spine(&p.parts[i]);
                (spine[spine.len() - 1].position - spine[0].position).normalize()
            };
            let both = (length(&new) / length(&plain), way(&combed).y);
            if gap < 0.45 {
                seen += 1;
                assert!((both.0 - 2.).abs() < 1e-3, "{}", both.0);
                assert!(both.1 > 0.4 && both.1 >= way(&plain).y - 0.05, "{}", both.1);
                assert!((length(&combed) - length(&plain)).abs() < 1e-3);
            } else if gap > 1. {
                assert_eq!(both, (1., way(&plain).y));
            }
            assert_eq!(new.parts[i].key, part.key);
        }
        assert!(seen > 3, "{seen}");
    }

    #[test]
    fn stamps_are_where_they_were_put() {
        let (mut m, [trunk, _, _]) = example();
        let before = plant(&m);
        let host = before.parts[0];
        let put = |number, place, around: f32, size| Stamp {
            on: host.key,
            number,
            place,
            around,
            size,
        };
        let mut ids = Vec::new();
        for (kind, name) in [(Kind::Knot, "Knots"), (Kind::Branch, "Stubs")] {
            let id = m.add(kind, name, trunk).unwrap();
            let g = m.generator_mut(id).unwrap();
            g.set_number("count", 0.);
            g.stamped = vec![put(0, 0.3, 1., 0.05), put(1, 0.6, -2., 0.08)];
            ids.push(id);
        }
        assert_eq!(Model::from_json(&m.to_json()).unwrap(), m);
        let after = plant(&m);
        assert_eq!(after.parts.len(), before.parts.len() + 4);
        for id in ids {
            let g = m.generator(id).unwrap();
            for s in &g.stamped {
                let part = after.parts.iter().find(|p| p.key == stamped(g, s)).unwrap();
                assert_eq!((part.parent, part.place), (Some(0), s.place));
                let on = after.sample(&after.parts[0], s.place).unwrap();
                let out = Vec3::new(s.around.cos(), s.around.sin(), 0.);
                match part.shape {
                    Shape::Knot(k) => {
                        assert_eq!(k.around, s.around);
                        assert!((k.size.x - s.size).abs() < 1e-5);
                    }
                    Shape::Branch(b) => {
                        assert!((b.radius - s.size * 0.5).abs() < 1e-5);
                        let way = after.sample(part, 0.1).unwrap().position - on.position;
                        let way = on.rotation.conjugate() * way;
                        let flat = Vec3::new(way.x, way.y, 0.).normalize();
                        assert!(flat.dot(out) > 0.9, "{flat} {out}");
                    }
                    _ => panic!("nothing else was stamped"),
                }
            }
        }
        // Others stay where they are, and without the branch there are none.
        let g = m.generator_mut(trunk).unwrap();
        g.seed += 1;
        assert_eq!(plant(&m).parts.len(), before.parts.len());
        m.generator_mut(trunk).unwrap().seed -= 1;
        let leaf = m.generators().iter().find(|g| g.kind == Kind::Leaf);
        let leaf = leaf.unwrap().id;
        m.generator_mut(leaf).unwrap().stamped = vec![put(0, 0.5, 0., 0.1)];
        assert!(Model::from_json(&m.to_json()).is_err());
    }
}
