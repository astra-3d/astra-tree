//! Limbs that are changed by hand: what there is of them, and everything that can be done to
//! them. `hand` is the pointer that does it.
//!
//! What is drawn becomes [`Limb`]s of the selected generator. If its limbs grew by chance until
//! then, they are taken over as they are with the first change, so nothing disappears.
use super::viewer::{Lens, apart};
use astra::Point;
use glam::{Quat, Vec3, Vec4};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use tree_grow::Part;
use tree_grow::trace::{Skeleton, bend, closest, on_path, thinned, trace, turn};
use tree_model::{GeneratorId, Kind, Limb, MAX_LIMBS, Model, ModelError};

/// How far beside something the pointer may be, in pixels.
pub const REACH: f32 = 7.;
/// Numbers of new limbs start here, where no limb that grew by chance has one.
const NEW: u32 = 1 << 20;
/// With more points than this, only those of some limbs are shown, or they hide the plant.
const MANY: usize = 300;

/// The chosen limbs, each with the points that are chosen on it. Without any, it is chosen as
/// a whole.
pub type Picks = BTreeMap<usize, BTreeSet<usize>>;

/// A limb as a whole.
pub fn whole(limb: usize) -> Picks {
    [(limb, BTreeSet::new())].into()
}
/// One point.
pub fn single(limb: usize, point: usize) -> Picks {
    [(limb, [point].into())].into()
}

/// What can be done to all that is chosen, at once.
#[derive(Clone, Copy)]
pub enum Change {
    /// By so many metres.
    Move(Vec3),
    /// Around an axis, in radians. Every limb turns around its own first chosen point, so that
    /// none is torn off.
    Turn(Vec3, f32),
    /// Every limb around itself, with all that is on it, in radians.
    Roll(f32),
    /// Longer or shorter, from there as well.
    Size(f32),
    /// Thicker or thinner.
    Thick(f32),
}

/// The generator that can be drawn on, or why there is none.
pub enum Pad {
    Ready(Board),
    /// Something else is selected.
    Other,
    /// There are more branches than anyone draws.
    Crowded(usize),
}
/// Wood under the pointer.
#[derive(Clone, Copy)]
pub struct Wood {
    /// Its place in the limbs. Without one, it is what they grow on.
    pub limb: Option<usize>,
    /// In the middle of the wood.
    pub place: Vec3,
    pub radius: f32,
}
/// Everything that is needed to draw on a generator.
pub struct Board {
    pub id: GeneratorId,
    pub skeleton: Skeleton,
    /// The limbs with the points that can be dragged.
    pub limbs: Vec<Limb>,
    /// The size of the plant, by which the limbs in the model are smaller.
    scale: f32,
    /// Whether they grow from the ground.
    pub ground: bool,
}
impl Pad {
    pub fn of(model: &Model, id: Option<GeneratorId>) -> Self {
        let g = id.and_then(|id| model.generator(id));
        let Some(g) = g.filter(|g| g.kind == Kind::Branch) else {
            return Self::Other;
        };
        let limbs = match trace(model, g.id) {
            Ok(limbs) => limbs,
            Err(count) => return Self::Crowded(count),
        };
        let Some(skeleton) = Skeleton::new(model, g.id) else {
            return Self::Other;
        };
        let parent = g.parent.and_then(|p| model.generator(p));
        Self::Ready(Board {
            id: g.id,
            skeleton,
            limbs,
            scale: model.generators()[0].number("scale").max(1e-6),
            ground: parent.is_some_and(|p| p.kind == Kind::Tree),
        })
    }
    /// The same, kept for a while, as the pointer asks with every move. A drag asks for how it
    /// was and for how it is now.
    pub fn kept(model: &Rc<Model>, id: Option<GeneratorId>) -> Rc<Self> {
        type Last = Vec<(Rc<Model>, Option<GeneratorId>, Rc<Pad>)>;
        thread_local! {
            static LAST: RefCell<Last> = const { RefCell::new(Vec::new()) };
        }
        LAST.with_borrow_mut(|last| {
            let same = |l: &(Rc<Model>, _, _)| Rc::ptr_eq(&l.0, model) && l.1 == id;
            let found = match last.iter().position(same) {
                Some(i) => last.remove(i),
                None => (model.clone(), id, Rc::new(Self::of(model, id))),
            };
            let pad = found.2.clone();
            last.insert(0, found);
            last.truncate(3);
            pad
        })
    }
}

impl Board {
    /// Where a point of a limb is, in metres.
    pub fn point(&self, limb: usize, i: usize) -> Vec3 {
        Vec4::from(self.limbs[limb].points[i]).truncate() * self.scale
    }
    /// Whether there are too many points to show all.
    pub fn is_crowded(&self) -> bool {
        self.limbs.iter().map(|l| l.points.len()).sum::<usize>() > MANY
    }
    /// The point of a limb under the pointer, among the limbs that `asked` lets through.
    pub fn point_at(
        &self,
        lens: &Lens,
        p: Point,
        asked: impl Fn(usize) -> bool,
    ) -> Option<(usize, usize)> {
        let all = (0..self.limbs.len()).filter(|&l| asked(l));
        let all = all.flat_map(|l| (0..self.limbs[l].points.len()).map(move |i| (l, i)));
        let gaps = all.filter_map(|(l, i)| Some((apart(lens.see(self.point(l, i))?, p), (l, i))));
        let near = gaps.min_by(|a, b| a.0.total_cmp(&b.0))?;
        (near.0 <= REACH + 2.).then_some(near.1)
    }
    /// The wood under the pointer, of the limbs and of what they grow on.
    pub fn wood_at(&self, lens: &Lens, p: Point) -> Option<Wood> {
        let limbs = self.skeleton.limbs().enumerate();
        let limbs = limbs.map(|(i, part)| (Some(i), part));
        let all = limbs.chain(self.skeleton.hosts().map(|part| (None, part)));
        self.wood(lens, p, all, REACH)
    }
    /// All points that are seen inside a closed line.
    pub fn inside(&self, lens: &Lens, line: &[Point]) -> Picks {
        let mut out = Picks::new();
        for (l, limb) in self.limbs.iter().enumerate() {
            for i in 0..limb.points.len() {
                if lens
                    .see(self.point(l, i))
                    .is_some_and(|p| encloses(line, p))
                {
                    out.entry(l).or_default().insert(i);
                }
            }
        }
        out
    }
    /// Those of some picks that are there.
    pub fn valid(&self, picks: &Picks) -> Picks {
        let mut out = Picks::new();
        for (&l, points) in picks {
            let Some(limb) = self.limbs.get(l) else {
                continue;
            };
            let left: BTreeSet<usize> = points.range(..limb.points.len()).copied().collect();
            if points.is_empty() || !left.is_empty() {
                out.insert(l, left);
            }
        }
        out
    }
    /// The point that a limb turns around.
    pub fn pivot(&self, limb: usize, points: &BTreeSet<usize>) -> usize {
        let last = self.limbs[limb].points.len() - 1;
        // Nothing is beyond the tip, so with that alone all of the limb turns.
        points.first().copied().filter(|&i| i < last).unwrap_or(0)
    }
    /// A number that no limb has.
    fn number(&self) -> u32 {
        let taken = self.limbs.iter().filter_map(|l| l.number);
        taken.map(|n| n + 1).max().unwrap_or(0).max(NEW)
    }
    /// The wood at a point: the one that is met first, or passed closest.
    pub fn wood<'a>(
        &'a self,
        lens: &Lens,
        p: Point,
        all: impl Iterator<Item = (Option<usize>, &'a Part)>,
        reach: f32,
    ) -> Option<Wood> {
        let mut best: Option<((f32, f32), Wood)> = None;
        for (limb, part) in all {
            // Of one branch the place under the pointer, however thick it is.
            let mut own: Option<(f32, f32, Wood)> = None;
            for pair in self.skeleton.plant.spine(part).windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let (Some(from), Some(to)) = (lens.see(a.position), lens.see(b.position)) else {
                    continue;
                };
                let way = to - from;
                let off = p - from;
                let square = (way.x * way.x + way.y * way.y).max(1e-6);
                let t = ((off.x * way.x + off.y * way.y) / square).clamp(0., 1.);
                let place = a.position.lerp(b.position, t);
                let radius = a.radius + (b.radius - a.radius) * t;
                let far = lens.depth(place);
                let wide = radius * lens.pixels(far);
                let gap = apart(from + way * t, p) - wide;
                if own.as_ref().is_none_or(|o| gap < o.0) {
                    let wood = Wood {
                        limb,
                        place,
                        radius,
                    };
                    own = Some((gap, far, wood));
                }
            }
            if let Some((gap, far, wood)) = own.filter(|o| o.0 <= reach) {
                let score = (gap.max(0.), far);
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, wood));
                }
            }
        }
        best.map(|b| b.1)
    }
    /// Changes the limbs in a model, after taking over those that grew by chance.
    fn change(&self, model: &mut Model, change: impl FnOnce(&mut Model)) -> Result<(), ModelError> {
        if let Some(g) = model.generator_mut(self.id)
            && g.drawn.is_empty()
        {
            g.drawn.clone_from(&self.limbs);
            // Those that it repeated are among them.
            g.set_number("repeat", 0.);
        }
        change(model);
        for g in model.generators() {
            Limb::check(&g.drawn).map_err(ModelError::Hierarchy)?;
        }
        Ok(())
    }
    /// Adds a limb along a path in metres. Returns its place.
    pub fn add(
        &self,
        model: &mut Model,
        line: &[Vec3],
        on: Option<Wood>,
    ) -> Result<usize, ModelError> {
        if self.limbs.len() >= MAX_LIMBS {
            return Err(ModelError::Hierarchy("there are too many drawn limbs"));
        }
        let points = shaped(line, on.map(|w| w.radius));
        let points = points
            .iter()
            .map(|p| (Vec4::from(*p) / self.scale).to_array());
        let limb = Limb {
            on: on.and_then(|w| w.limb).map(|i| i as u16),
            number: Some(self.number()),
            roll: 0.,
            points: points.collect(),
        };
        self.change(model, |m| {
            if let Some(g) = m.generator_mut(self.id) {
                g.drawn.push(limb);
            }
        })?;
        Ok(self.limbs.len())
    }
    /// Changes what is chosen. Points beside a chosen one go along up to `reach` away, as a
    /// share of the limb. It starts from the limbs of this board, whatever `model` has by now.
    pub fn transform(
        &self,
        model: &mut Model,
        picks: &Picks,
        change: Change,
        reach: f32,
    ) -> Result<(), ModelError> {
        self.change(model, |m| {
            // Limbs come after those that they grow on, and have been carried along by them.
            for (&limb, points) in picks {
                let old = &self.limbs[limb].points;
                let Some(g) = m.generator_mut(self.id) else {
                    return;
                };
                if let Change::Roll(by) = change {
                    let points = &g.drawn[limb].points;
                    let [base, tip] =
                        [points[0], points[points.len() - 1]].map(|p| Vec4::from(p).truncate());
                    let axis = (tip - base).normalize_or(Vec3::Y);
                    turn(m, self.id, limb, base, Quat::from_axis_angle(axis, by));
                    continue;
                }
                let mut now = g.drawn[limb].points.clone();
                let shares = shares(&lengths(old), points, reach);
                if let Change::Thick(by) = change {
                    for (p, share) in now.iter_mut().zip(shares) {
                        p[3] = (p[3] * (1. + (by - 1.) * share)).clamp(1e-3, 10.);
                    }
                    g.drawn[limb].points = now;
                    continue;
                }
                let first = self.pivot(limb, points);
                let pivot = Vec4::from(now[first]).truncate();
                for (k, p) in now.iter_mut().enumerate() {
                    let here = Vec4::from(*p).truncate();
                    let goes = k > first && (points.len() < 2 || points.contains(&k));
                    let to = match change {
                        Change::Move(by) => {
                            let to = Vec4::from(old[k]).truncate() + by / self.scale;
                            here.lerp(to, shares[k])
                        }
                        Change::Turn(axis, by) if goes => {
                            pivot + Quat::from_axis_angle(axis, by) * (here - pivot)
                        }
                        Change::Size(by) if goes => pivot + (here - pivot) * by,
                        _ => here,
                    };
                    *p = to.extend(p[3]).to_array();
                }
                if matches!(change, Change::Move(_)) && shares[0] == 1. {
                    // Its base stays on the wood, and the rest follows that.
                    let base = Vec4::from(now[0]).truncate();
                    let by = self.seat(m, limb, base) - base;
                    for (p, share) in now.iter_mut().zip(shares) {
                        *p = (Vec4::from(*p) + (by * share).extend(0.)).to_array();
                    }
                }
                bend(m, self.id, limb, now);
            }
        })
    }
    /// The place closest to `p` where a limb can grow, in the measure of the model.
    fn seat(&self, model: &Model, limb: usize, p: Vec3) -> Vec3 {
        let drawn = model.generator(self.id).map(|g| &g.drawn);
        let on = self.limbs[limb].on.map(usize::from);
        if let Some(on) = on.and_then(|on| drawn?.get(on)) {
            let place = on_path(&on.points, closest(&on.points, p));
            return Vec4::from(place).truncate();
        }
        if self.ground {
            return Vec3::new(p.x, self.limbs[limb].points[0][1], p.z);
        }
        let mut best = (f32::INFINITY, p);
        for host in self.skeleton.hosts() {
            for pair in self.skeleton.plant.spine(host).windows(2) {
                let [a, b] = [pair[0], pair[1]].map(|q| q.position / self.scale);
                let way = b - a;
                let t = (p - a).dot(way) / way.length_squared().max(1e-12);
                let place = a + way * t.clamp(0., 1.);
                let gap = place.distance_squared(p);
                if gap < best.0 {
                    best = (gap, place);
                }
            }
        }
        best.1
    }
    /// Takes the chosen points away. Limbs that are chosen as a whole, or have too few points
    /// left, go with all that is drawn on them.
    pub fn remove(&self, model: &mut Model, picks: &Picks) -> Result<(), ModelError> {
        self.change(model, |m| {
            let Some(g) = m.generator_mut(self.id) else {
                return;
            };
            // From the last one, as those behind a limb move up.
            for (&limb, chosen) in picks.iter().rev() {
                let points = &mut g.drawn[limb].points;
                if chosen.is_empty() || chosen.contains(&0) || points.len() < chosen.len() + 2 {
                    Limb::remove(&mut g.drawn, limb);
                    continue;
                }
                let mut i = 0;
                points.retain(|_| {
                    i += 1;
                    !chosen.contains(&(i - 1))
                });
            }
        })
    }
    /// Takes the trembling out of what is chosen.
    pub fn smooth(&self, model: &mut Model, picks: &Picks) -> Result<(), ModelError> {
        self.change(model, |m| {
            for (&limb, chosen) in picks {
                let Some(g) = m.generator_mut(self.id) else {
                    return;
                };
                let old = g.drawn[limb].points.clone();
                let mut now = old.clone();
                for i in 1..old.len() - 1 {
                    if chosen.is_empty() || chosen.contains(&i) {
                        let [a, b, c] = [old[i - 1], old[i], old[i + 1]].map(Vec4::from);
                        now[i] = (b * 0.5 + (a + c) * 0.25).to_array();
                    }
                }
                bend(m, self.id, limb, now);
            }
        })
    }
    /// Copies the chosen limbs, turned a little around their base. Returns the copies.
    pub fn duplicate(&self, model: &mut Model, picks: &Picks) -> Result<Picks, ModelError> {
        let mut out = Picks::new();
        self.change(model, |m| {
            let Some(g) = m.generator_mut(self.id) else {
                return;
            };
            for (number, &limb) in (self.number()..).zip(picks.keys()) {
                let mut copy = self.limbs[limb].clone();
                let base = Vec4::from(copy.points[0]).truncate();
                for p in &mut copy.points {
                    let off = Vec4::from(*p).truncate() - base;
                    let to = base + Quat::from_rotation_y(0.7) * off;
                    *p = to.extend(p[3]).to_array();
                }
                copy.number = Some(number);
                out.insert(g.drawn.len(), BTreeSet::new());
                g.drawn.push(copy);
            }
        })?;
        Ok(out)
    }
    /// Cuts a limb off at a place in metres, with everything that is drawn beyond it.
    pub fn cut(&self, model: &mut Model, limb: usize, place: Vec3) -> Result<(), ModelError> {
        let old = &self.limbs[limb].points;
        let (i, t) = closest(old, place / self.scale);
        let base = |of: &Limb| Vec4::from(of.points[0]).truncate();
        let gap = |of: &Limb, p: Vec3| {
            let at = on_path(&of.points, closest(&of.points, p));
            Vec4::from(at).truncate().distance_squared(p)
        };
        let beyond = |of: &Limb| {
            let at = closest(old, base(of));
            at.0 as f32 + at.1 > i as f32 + t
        };
        self.change(model, |m| {
            let others: Vec<_> = m.generators().iter().map(|g| (g.id, g.parent)).collect();
            for (id, parent) in others {
                let Some(g) = m.generator_mut(id).filter(|_| parent == Some(self.id)) else {
                    continue;
                };
                for k in (0..g.drawn.len()).rev() {
                    let on = &g.drawn[k];
                    let host = (0..self.limbs.len()).min_by(|&a, &b| {
                        let [a, b] = [a, b].map(|l| gap(&self.limbs[l], base(on)));
                        a.total_cmp(&b)
                    });
                    if on.on.is_none() && host == Some(limb) && beyond(on) {
                        Limb::remove(&mut g.drawn, k);
                    }
                }
            }
            let Some(g) = m.generator_mut(self.id) else {
                return;
            };
            for k in (limb + 1..g.drawn.len()).rev() {
                let on = g.drawn.get(k);
                if on.is_some_and(|on| on.on == Some(limb as u16) && beyond(on)) {
                    Limb::remove(&mut g.drawn, k);
                }
            }
            let mut left = old[..=i].to_vec();
            if t > 0.05 || left.len() < 2 {
                left.push(on_path(old, (i, t.max(0.05))));
            }
            g.drawn[limb].points = left;
        })
    }
    /// Adds a point to a limb at a place in metres. Returns which one it is.
    pub fn split(&self, model: &mut Model, limb: usize, place: Vec3) -> Result<usize, ModelError> {
        let points = &self.limbs[limb].points;
        let (i, t) = closest(points, place / self.scale);
        if !(0.05..=0.95).contains(&t) {
            return Ok(i + usize::from(t > 0.5));
        }
        let point = on_path(points, (i, t));
        self.change(model, |m| {
            if let Some(g) = m.generator_mut(self.id) {
                g.drawn[limb].points.insert(i + 1, point);
            }
        })?;
        Ok(i + 1)
    }
}

/// Whether a point is inside a closed line.
fn encloses(line: &[Point], p: Point) -> bool {
    let mut inside = false;
    for (i, a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            inside = !inside;
        }
    }
    inside
}
/// How far along a limb each of its points is.
fn lengths(points: &[[f32; 4]]) -> Vec<f32> {
    let mut far = vec![0.];
    for w in points.windows(2) {
        let [a, b] = [w[0], w[1]].map(|p| Vec4::from(p).truncate());
        far.push(far[far.len() - 1] + a.distance(b));
    }
    far
}
/// How much each point goes along with the chosen ones.
fn shares(far: &[f32], chosen: &BTreeSet<usize>, reach: f32) -> Vec<f32> {
    if chosen.is_empty() {
        return vec![1.; far.len()];
    }
    if let (Some(&i), 1) = (chosen.first(), chosen.len()) {
        return match i {
            // The base takes the whole limb along, and the tip bends most of it.
            0 if reach > 0. => vec![1.; far.len()],
            i if i == far.len() - 1 => pulled(far, i, (reach * 2.8).min(1.)),
            i => pulled(far, i, reach),
        };
    }
    let mut out = vec![0_f32; far.len()];
    for &i in chosen {
        for (all, own) in out.iter_mut().zip(pulled(far, i, reach)) {
            *all = all.max(own);
        }
    }
    out
}
/// How much each point goes along when `i` is dragged. The limb bends there, and both ends stay.
fn pulled(far: &[f32], i: usize, reach: f32) -> Vec<f32> {
    let (here, length) = (far[i], far[far.len() - 1]);
    let share = |(k, &place): (usize, &f32)| {
        if k == i {
            return 1.;
        }
        let (room, next) = if place < here {
            (here, here - far[i.max(1) - 1])
        } else {
            (length - here, far[(i + 1).min(far.len() - 1)] - here)
        };
        // At least the next point goes along a good part, or the limb gets a sharp corner.
        let wide = if reach > 0. { next * 1.8 } else { 0. };
        let wide = (length * reach).max(wide).min(room).max(1e-6);
        let t = ((place - here).abs() / wide).min(1.);
        1. - t * t * (3. - 2. * t)
    };
    far.iter().enumerate().map(share).collect()
}

/// A path of a hand as a limb: without its trembling, and thinner towards the tip. `on` is the
/// radius of what it grows on.
fn shaped(line: &[Vec3], on: Option<f32>) -> Vec<[f32; 4]> {
    let mut line = line.to_vec();
    for _ in 0..3 {
        let old = line.clone();
        for i in 1..line.len().saturating_sub(1) {
            line[i] = (old[i - 1] + old[i] * 2. + old[i + 1]) * 0.25;
        }
    }
    let steps: Vec<f32> = line.windows(2).map(|w| w[0].distance(w[1])).collect();
    let length = steps.iter().sum::<f32>().max(1e-3);
    let own = length * 0.045;
    let thick = on.map_or(own, |r| own.min(r * 0.7)).max(0.003);
    let mut far = 0.;
    let points = line.iter().enumerate().map(|(i, p)| {
        if i > 0 {
            far += steps[i - 1];
        }
        let left = (1. - far / length).max(0.);
        p.extend((thick * left.powf(0.85)).max(0.001)).to_array()
    });
    let few = thinned(&points.collect::<Vec<_>>(), length * 0.012);
    // Straight ones need hardly any points, but someone may want to bend them.
    let mut out = vec![few[0]];
    for i in 0..few.len() - 1 {
        let [a, b] = [few[i], few[i + 1]].map(|p| Vec4::from(p).truncate());
        let parts = (a.distance(b) / (length * 0.22)).ceil().max(1.) as usize;
        out.extend((1..parts).map(|k| on_path(&few, (i, k as f32 / parts as f32))));
        out.push(few[i + 1]);
    }
    out
}

/// Whether something green, or in blossom, grows on what a generator makes.
pub fn has_leaves(model: &Model, id: GeneratorId) -> bool {
    model.generators().iter().any(|g| {
        let thin = matches!(
            g.kind,
            Kind::Leaf | Kind::Frond | Kind::Blob | Kind::Canopy | Kind::Reference | Kind::Mesh
        );
        thin && !g.hidden && model.is_within(g.id, id)
    })
}
/// The generator on another one that a new limb should belong to, so that leaves grow on it:
/// boughs on a trunk, and drawn limbs on anything, as they do not grow by chance.
pub fn bearer(model: &Model, id: GeneratorId) -> Option<GeneratorId> {
    let own = model.generator(id)?;
    let trunk = own.parent.and_then(|p| model.generator(p))?.kind == Kind::Tree;
    let mut all = model.generators().iter();
    let next = all.find(|g| {
        g.parent == Some(id)
            && g.kind == Kind::Branch
            && !g.hidden
            && (trunk || !g.drawn.is_empty())
            && has_leaves(model, g.id)
    })?;
    trace(model, next.id).is_ok().then_some(next.id)
}
/// The limb under the pointer, whichever generator it belongs to.
pub fn anywhere(model: &Rc<Model>, lens: &Lens, p: Point) -> Option<(GeneratorId, usize)> {
    let mut best: Option<((bool, f32), GeneratorId, usize)> = None;
    for g in model.generators() {
        let Pad::Ready(board) = Pad::of(model, Some(g.id)) else {
            continue;
        };
        let limbs = board.skeleton.limbs().enumerate();
        let wood = board.wood(lens, p, limbs.map(|(i, part)| (Some(i), part)), REACH);
        let Some((limb, wood)) = wood.and_then(|w| Some((w.limb?, w))) else {
            continue;
        };
        // What is seen in front comes first, and then what is only close to the pointer.
        let gap = lens.see(wood.place).map_or(f32::INFINITY, |q| apart(q, p));
        let size = lens.pixels(lens.depth(wood.place));
        let beside = gap > (wood.radius * size).max(1.5);
        let rank = if beside {
            gap
        } else {
            lens.depth(wood.place) - wood.radius
        };
        let rank = (beside, rank);
        if best.is_none_or(|b| rank < b.0) {
            best = Some((rank, g.id, limb));
        }
    }
    best.map(|(_, id, limb)| (id, limb))
}

#[cfg(test)]
mod tests {
    use super::super::viewer::Eye;
    use super::*;
    use astra::Rect;
    use tree_model::examples::EXAMPLES;

    fn oak() -> (Model, GeneratorId, GeneratorId) {
        let m = (EXAMPLES[0].model)();
        let id = |name| m.generators().iter().find(|g| g.name == name).unwrap().id;
        let (trunk, boughs) = (id("Trunk"), id("Boughs"));
        (m, trunk, boughs)
    }
    fn board(m: &Model, id: GeneratorId) -> Board {
        match Pad::of(m, Some(id)) {
            Pad::Ready(board) => board,
            _ => panic!("these can be drawn"),
        }
    }
    fn lens(m: &Model) -> Lens {
        let high = board(m, m.generators()[1].id);
        let top = high.skeleton.plant.points.last().unwrap().position.y;
        let eye = Eye::framing([[-4., 0., -4.], [4., top, 4.]]);
        Lens::new(eye, Rect::from_xywh(10., 20., 900., 600.))
    }
    fn set<const N: usize>(all: [usize; N]) -> BTreeSet<usize> {
        all.into()
    }

    #[test]
    fn a_stroke_becomes_a_limb_and_the_others_stay() {
        let (mut m, _, boughs) = oak();
        let b = board(&m, boughs);
        let lens = lens(&m);
        let trunk = b.skeleton.hosts().next().unwrap();
        let base = b.skeleton.plant.sample(trunk, 0.5).unwrap();
        let from = lens.see(base.position).unwrap();
        let on = b.wood(&lens, from, b.skeleton.hosts().map(|p| (None, p)), REACH);
        let on = on.unwrap();
        assert!(on.place.distance(base.position) < 0.05);
        let line: Vec<Vec3> = (0..40)
            .map(|i| {
                let p = Point::new(from.x + i as f32 * 5., from.y - i as f32 * 3.);
                lens.beside(p, on.place).unwrap()
            })
            .collect();
        let before = b.limbs.len();
        assert_eq!(b.add(&mut m, &line, Some(on)).unwrap(), before);
        let after = board(&m, boughs);
        assert_eq!(after.limbs.len(), before + 1);
        assert_eq!(after.limbs[..before], b.limbs[..]);
        let new = &after.limbs[before];
        let points = new.points.len();
        assert!((5..9).contains(&points), "{points} for a straight line");
        assert!(new.points[0][3] < on.radius);
        // It is where it was drawn.
        let tip = after.point(before, new.points.len() - 1);
        assert!(apart(lens.see(tip).unwrap(), lens.see(line[39]).unwrap()) < 1.);
        let seen = lens.see(tip).unwrap();
        let wood = after.wood_at(&lens, seen).unwrap();
        assert_eq!(wood.limb, Some(before));
        assert_eq!(
            after.point_at(&lens, seen, |_| true),
            Some((before, points - 1))
        );
    }

    #[test]
    fn crowds_cannot_be_drawn() {
        let (m, ..) = oak();
        let id = |name| m.generators().iter().find(|g| g.name == name).unwrap().id;
        assert!(matches!(Pad::of(&m, Some(id("Shoots"))), Pad::Crowded(n) if n > MAX_LIMBS));
        assert!(matches!(Pad::of(&m, Some(m.root())), Pad::Other));
        assert!(matches!(Pad::of(&m, None), Pad::Other));
    }

    /// A limb on the trunk belongs to the boughs, or it would stay bare.
    #[test]
    fn limbs_go_where_leaves_grow() {
        for (name, from, to) in [
            ("Sakura", "Trunk", Some("Limbs")),
            ("Sakura", "Limbs", None),
            ("Oak", "Trunk", Some("Boughs")),
            ("Oak", "Boughs", None),
            ("Ivy trunk", "Roots", None),
        ] {
            let m = (EXAMPLES.iter().find(|e| e.name == name).unwrap().model)();
            let id = |name| m.generators().iter().find(|g| g.name == name).unwrap().id;
            assert_eq!(bearer(&m, id(from)), to.map(id), "{name}: {from}");
        }
    }

    #[test]
    fn a_limb_bends_where_it_is_pulled() {
        let far = [0., 1., 2., 2.2, 3., 4.];
        let middle = shares(&far, &set([2]), 0.25);
        assert_eq!((middle[0], middle[2], middle[5]), (0., 1., 0.));
        assert!(middle[3] > 0.8, "close ones go along, or there is a kink");
        assert!(middle[1] > 0.2 && middle[1] < 0.6 && middle[4] == 0.);
        // Even right beside the tip, that stays.
        assert_eq!(shares(&[0., 1., 3.9, 4.], &set([2]), 0.25)[3], 0.);
        let tip = shares(&far, &set([5]), 0.25);
        assert!(tip[0] == 0. && tip[4] > tip[3] && tip[3] > tip[2] && tip[5] == 1.);
        assert_eq!(shares(&far, &set([0]), 0.25), [1.; 6]);
        assert_eq!(shares(&far, &set([]), 0.25), [1.; 6]);
        // Alone without any reach, and all that are chosen together.
        assert_eq!(shares(&far, &set([0]), 0.), [1., 0., 0., 0., 0., 0.]);
        let two = shares(&far, &set([1, 4]), 0.);
        assert_eq!(two, [0., 1., 0., 0., 1., 0.]);
    }

    #[test]
    fn a_line_goes_around_points() {
        let line = [(0., 0.), (10., 0.), (10., 10.), (5., 3.), (0., 10.)];
        let line = line.map(|(x, y)| Point::new(x, y));
        assert!(encloses(&line, Point::new(1., 5.)) && encloses(&line, Point::new(9., 5.)));
        assert!(!encloses(&line, Point::new(5., 8.)) && !encloses(&line, Point::new(11., 5.)));
        assert!(!encloses(&[], Point::new(0., 0.)));
    }

    #[test]
    fn many_points_are_changed_at_once() {
        let (m, _, boughs) = oak();
        let b = board(&m, boughs);
        let last = |l: usize| b.limbs[l].points.len() - 1;
        let place = |b: &Board, l, i| b.point(l, i);
        let picks: Picks = [(0, set([1, last(0)])), (2, set([last(2)]))].into();
        let by = Vec3::new(0.1, 0.3, 0.);
        let mut moved = m.clone();
        b.transform(&mut moved, &picks, Change::Move(by), 0.)
            .unwrap();
        let after = board(&moved, boughs);
        for l in 0..b.limbs.len() {
            for i in 0..=last(l) {
                let chosen = picks.get(&l).is_some_and(|p| p.contains(&i));
                let to = place(&b, l, i) + if chosen { by } else { Vec3::ZERO };
                assert!(
                    place(&after, l, i).distance(to) < 1e-3,
                    "limb {l}, point {i}"
                );
            }
        }
        // Turned and resized limbs stay on the wood, and keep their length or shape.
        let both: Picks = whole(0).into_iter().chain(whole(1)).collect();
        for change in [Change::Turn(Vec3::Z, 0.5), Change::Size(1.5)] {
            let mut turned = m.clone();
            b.transform(&mut turned, &both, change, 0.25).unwrap();
            let after = board(&turned, boughs);
            let longer = if matches!(change, Change::Size(_)) {
                1.5
            } else {
                1.
            };
            for l in [0, 1] {
                assert!(place(&after, l, 0).distance(place(&b, l, 0)) < 1e-3);
                let length = |b: &Board| lengths(&b.limbs[l].points)[last(l)];
                assert!((length(&after) / length(&b) - longer).abs() < 1e-3);
                assert!(place(&after, l, last(l)).distance(place(&b, l, last(l))) > 0.1);
            }
            assert_eq!(after.limbs[2..], b.limbs[2..]);
        }
        // Around itself, both ends stay.
        let mut rolled = m.clone();
        b.transform(&mut rolled, &both, Change::Roll(1.), 0.25)
            .unwrap();
        let after = board(&rolled, boughs);
        for l in [0, 1] {
            for i in [0, last(l)] {
                assert!(place(&after, l, i).distance(place(&b, l, i)) < 1e-2);
            }
            assert_ne!(after.limbs[l].roll, b.limbs[l].roll);
        }
        let mut thick = m.clone();
        b.transform(&mut thick, &both, Change::Thick(2.), 0.25)
            .unwrap();
        let after = board(&thick, boughs);
        assert!((after.limbs[1].points[1][3] / b.limbs[1].points[1][3] - 2.).abs() < 1e-3);
    }

    #[test]
    fn limbs_are_copied_smoothed_cut_and_removed() {
        let (m, _, boughs) = oak();
        let b = board(&m, boughs);
        let count = b.limbs.len();
        let both: Picks = whole(0).into_iter().chain(whole(1)).collect();
        let mut more = m.clone();
        let copies = b.duplicate(&mut more, &both).unwrap();
        let after = board(&more, boughs);
        assert_eq!(
            copies.keys().copied().collect::<Vec<_>>(),
            [count, count + 1]
        );
        assert_eq!(after.limbs.len(), count + 2);
        assert_ne!(after.limbs[count].number, after.limbs[count + 1].number);
        assert_eq!(after.limbs[count].points[0], b.limbs[0].points[0]);

        let mut calm = m.clone();
        b.smooth(&mut calm, &both).unwrap();
        let after = board(&calm, boughs);
        let ends = |b: &Board| (b.limbs[0].points[0], b.limbs[0].points.last().copied());
        assert_eq!(ends(&after), ends(&b));
        assert_ne!(after.limbs[0], b.limbs[0]);

        let mut short = m.clone();
        let points = b.limbs[0].points.len();
        let place = b.point(0, points / 2);
        b.cut(&mut short, 0, place).unwrap();
        let after = board(&short, boughs);
        let tip = after.point(0, after.limbs[0].points.len() - 1);
        assert!(tip.distance(place) < 0.1 && after.limbs.len() == count);

        let mut fewer = m.clone();
        b.remove(&mut fewer, &both).unwrap();
        assert_eq!(board(&fewer, boughs).limbs.len(), count - 2);
        let mut fewer = m.clone();
        b.remove(&mut fewer, &single(0, 1)).unwrap();
        assert_eq!(board(&fewer, boughs).limbs[0].points.len(), points - 1);
    }

    /// Cutting a trunk takes the boughs above with it, and no others.
    #[test]
    fn nothing_hangs_in_the_air_after_a_cut() {
        let (m, trunk, boughs) = oak();
        let all = board(&m, boughs);
        let mut m = m;
        all.smooth(&mut m, &whole(0)).unwrap();
        let b = board(&m, trunk);
        let half = b
            .skeleton
            .plant
            .sample(b.skeleton.limbs().next().unwrap(), 0.5);
        let half = half.unwrap().position;
        b.cut(&mut m, 0, half).unwrap();
        let left = &m.generator(boughs).unwrap().drawn;
        assert!(!left.is_empty() && left.len() < all.limbs.len());
        for limb in left {
            assert!(limb.points[0][1] * all.scale < half.y + 0.3);
        }
    }
}
