//! Age, health, season and snow: the same plant at another time.
//!
//! A model says what a plant is like when it is grown and well. [`Model::lived`] turns those
//! rules into the ones of a sapling, an old or a dead plant, in any season. The model itself
//! stays as people made it, and generators keep their places.
use crate::material::{Material, Step};
use crate::{Generator, GeneratorId, Kind, Limb, Model, Value};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// A time of the year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Season {
    /// Whatever the model shows: a cherry in blossom, a maple in its red.
    #[default]
    Any,
    /// Small fresh leaves, and blossoms.
    Spring,
    /// All leaves, in green.
    Summer,
    /// The colours of autumn, and the first gaps.
    Autumn,
    /// Bare, but for evergreens.
    Winter,
}
impl Season {
    /// All of them, as in the editor.
    pub const ALL: [Self; 5] = [
        Self::Any,
        Self::Spring,
        Self::Summer,
        Self::Autumn,
        Self::Winter,
    ];
    /// Its name in the editor.
    pub fn name(self) -> &'static str {
        match self {
            Self::Any => "As made",
            Self::Spring => "Spring",
            Self::Summer => "Summer",
            Self::Autumn => "Autumn",
            Self::Winter => "Winter",
        }
    }
}

/// When a plant is seen.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Life {
    /// 1 is grown, as the model says. Lower is younger, more is older.
    pub age: f32,
    /// 1 is well, 0 is dead.
    pub health: f32,
    /// The time of the year.
    pub season: Season,
    /// How much snow lies on it, from 0 to 1.
    pub snow: f32,
}
impl Default for Life {
    fn default() -> Self {
        Self {
            age: 1.,
            health: 1.,
            season: Season::Any,
            snow: 0.,
        }
    }
}

/// A name for an age and a health.
pub struct Stage {
    /// What people call it.
    pub name: &'static str,
    /// Its [`Life::age`].
    pub age: f32,
    /// Its [`Life::health`].
    pub health: f32,
}
/// From a sapling to dead wood.
pub const STAGES: [Stage; 6] = [
    stage("Sapling", 0.2, 1.),
    stage("Young", 0.55, 1.),
    stage("Grown", 1., 1.),
    stage("Old", 1.4, 0.9),
    stage("Dying", 1.2, 0.4),
    stage("Dead", 1.2, 0.),
];
const fn stage(name: &'static str, age: f32, health: f32) -> Stage {
    Stage { name, age, health }
}

impl Life {
    /// The youngest and the oldest.
    pub const AGES: (f32, f32) = (0.1, 1.5);

    /// Whether all numbers are in their range.
    pub(crate) fn is_sound(&self) -> bool {
        let share = |v: f32| (0. ..=1.).contains(&v);
        (Self::AGES.0..=Self::AGES.1).contains(&self.age) && share(self.health) && share(self.snow)
    }
    /// How tall it is, compared to when it is grown.
    fn size(&self) -> f32 {
        if self.age < 1. {
            0.08 + 0.92 * self.age
        } else {
            1. + 0.16 * (self.age - 1.)
        }
    }
}

type Rgb = [f32; 3];
const FRESH: Rgb = [158., 196., 74.];
const STRAW: Rgb = [190., 164., 104.];
const WITHERED: Rgb = [142., 108., 66.];
const DEAD_BARK: Rgb = [146., 136., 124.];
const COLD: Rgb = [52., 74., 58.];
const SNOW: Rgb = [236., 241., 247.];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.clamp(0., 1.))
}

/// The colour that is seen, whether it comes from a photo or from the settings.
fn seen(g: &Generator) -> Rgb {
    let own = g.color("color").map(f32::from);
    match g.texture() {
        Some(t) => mix(t.mean.map(f32::from), own, g.number("tint")),
        None => own,
    }
}
/// Gives it another colour, whatever it wears.
fn dye(g: &mut Generator, to: Rgb) {
    let [r, g_, b] = to.map(|v| v.round().clamp(0., 255.) as u8);
    if g.kind == Kind::Leaf {
        g.material = None;
    }
    g.set_choice("color", &format!("#{r:02x}{g_:02x}{b:02x}"));
    g.set_number("tint", 1.);
}
fn times(g: &mut Generator, key: &str, by: f32) {
    let v = g.number(key);
    if v != 0. && by != 1. {
        g.set_number(key, v * by);
    }
}
/// Leaves out this share of what is left.
fn thin(g: &mut Generator, share: f32) {
    let left = (1. - g.number("knockout")) * (1. - share.clamp(0., 1.));
    g.set_number("knockout", 1. - left);
}
/// Fewer parts on the same length, or more of them.
fn denser(g: &mut Generator, by: f32) {
    if g.choice("mode") == "interval" {
        times(g, "interval", 1. / by);
    } else {
        let count = g.number("count");
        if count > 1. {
            g.set_number("count", (count * by).round().max(1.));
        }
    }
}

/// What a generator is for the plant.
#[derive(Clone, Copy)]
struct Role {
    /// Branches below it.
    depth: u32,
    /// Something green grows on it, or on what grows on it.
    green: bool,
    /// Leaves grow right on it.
    twig: bool,
    /// Fronds grow on it.
    frond: bool,
    /// It grows on something that is a picture in games.
    pictured: bool,
}

impl Model {
    /// The rules of the plant at the time that [`Model::life`] says, with that time as the
    /// normal one. Growing and drawing start with this.
    pub fn lived(&self) -> Cow<'_, Self> {
        let late = |g: &Generator| g.choice("cycle") == "late" && !g.hidden;
        if self.life == Life::default() && !self.generators().iter().any(late) {
            return Cow::Borrowed(self);
        }
        let mut m = self.clone();
        let life = std::mem::take(&mut m.life);
        m.live(life);
        Cow::Owned(m)
    }

    fn roles(&self) -> BTreeMap<GeneratorId, Role> {
        let mut out: BTreeMap<GeneratorId, Role> = BTreeMap::new();
        for g in self.generators() {
            let above = g.parent.and_then(|p| out.get(&p)).map(|r| r.depth);
            let depth = above.map_or(0, |d| d + u32::from(g.kind == Kind::Branch));
            let (green, twig) = (is_green(g.kind), false);
            let frond = false;
            let on = g.parent.and_then(|p| self.generator(p));
            let pictured = on.is_some_and(|on| {
                on.kind == Kind::Branch && on.choice("cards") != "never" || out[&on.id].pictured
            });
            let role = Role {
                depth,
                green,
                twig,
                frond,
                pictured,
            };
            out.insert(g.id, role);
        }
        // Parents come before their children, so this hands it on all the way down.
        for g in self.generators().iter().rev() {
            // What a reference repeats counts as if it were there.
            let target = g.target.and_then(|t| out.get(&t)).is_some_and(|r| r.green);
            let green = target || out[&g.id].green;
            if let Some(r) = g.parent.and_then(|p| out.get_mut(&p)) {
                r.green |= green;
                r.twig |= g.kind == Kind::Leaf;
                r.frond |= g.kind == Kind::Frond;
            }
        }
        out
    }

    fn live(&mut self, life: Life) {
        let roles = self.roles();
        let ids: Vec<GeneratorId> = self.generators().iter().map(|g| g.id).collect();
        // Trees and bushes lose their leaves; grass and flowers wither as a whole.
        let woody = self.generators().iter().any(|g| {
            let thick = g.drawn.iter().any(|l| l.points[0][3] > 0.012);
            let grows = roles[&g.id].depth == 1 && g.kind == Kind::Branch;
            grows && (thick || g.number("radius") > 0.012)
        });
        for &id in &ids {
            let role = roles[&id];
            let Some(g) = self.generator_mut(id) else {
                continue;
            };
            grow_old(g, role, life, woody);
            if is_green(g.kind) {
                turn(g, life, woody);
            } else if g.kind == Kind::Branch || g.kind == Kind::Vine {
                wither(g, role, life, woody);
            } else if matches!(g.kind, Kind::Knot | Kind::Fin) {
                // Their bark is that of the trunk.
                let color = seen(g);
                if life.health < 1. {
                    dye(g, mix(color, DEAD_BARK, 0.6 * (1. - life.health)));
                }
            }
        }
        if life.age < 1. {
            self.straighten(1. - life.age);
        }
        if woody && life.health < 1. {
            self.fade_bark(1. - life.health);
        }
        if life.snow > 0. {
            self.snow_on(life.snow, &roles);
        }
        let root = self.root();
        if let Some(g) = self.generator_mut(root) {
            times(g, "scale", life.size());
        }
    }

    /// Bends of a drawn plant come with the years.
    fn straighten(&mut self, young: f32) {
        let ids: Vec<_> = (self.generators().iter())
            .filter(|g| !g.drawn.is_empty())
            .map(|g| (g.id, g.parent == Some(self.root())))
            .collect();
        // Where the middle of the trunk is at every height.
        let line = ids.iter().find(|(_, on_ground)| *on_ground);
        let Some(line) = line.and_then(|(id, _)| self.generator(*id)?.drawn.first().cloned())
        else {
            return;
        };
        let foot = line.points[0];
        let off = |y: f32| {
            let mut at = line.points[line.points.len() - 1];
            for w in line.points.windows(2) {
                if y <= w[1][1] {
                    let t = ((y - w[0][1]) / (w[1][1] - w[0][1]).max(1e-4)).clamp(0., 1.);
                    at = std::array::from_fn(|i| w[0][i] + (w[1][i] - w[0][i]) * t);
                    break;
                }
            }
            [
                (at[0] - foot[0]) * young * 0.8,
                (at[2] - foot[2]) * young * 0.8,
            ]
        };
        for (id, trunk) in ids {
            let Some(g) = self.generator_mut(id) else {
                continue;
            };
            let mut starts: Vec<[f32; 2]> = Vec::new();
            for limb in &mut g.drawn {
                // A limb moves as a whole, with the place where it starts.
                let whole = match limb.on {
                    Some(on) => starts[usize::from(on)],
                    None => off(limb.points[0][1]),
                };
                starts.push(whole);
                let follows = trunk && limb.on.is_none();
                for p in &mut limb.points {
                    let by = if follows { off(p[1]) } else { whole };
                    p[0] -= by[0];
                    p[2] -= by[1];
                    p[3] = (p[3] * (1. - 0.65 * young)).max(1e-4);
                }
            }
            if Limb::check(&g.drawn).is_err() {
                g.drawn.clear();
            }
        }
    }

    /// Bark of dead wood is grey and pale.
    fn fade_bark(&mut self, dead: f32) {
        let worn: Vec<_> = (self.generators().iter())
            .filter(|g| g.kind == Kind::Branch)
            .filter_map(|g| g.material)
            .collect();
        for id in worn {
            if let Some(m) = self.material_mut(id) {
                fade(m, dead);
            }
        }
    }

    fn snow_on(&mut self, snow: f32, roles: &BTreeMap<GeneratorId, Role>) {
        let on: Vec<_> = (self.generators().iter())
            .filter(|g| g.kind == Kind::Branch && !g.hidden && !roles[&g.id].twig)
            .filter(|g| g.choice("cards") == "never" && roles[&g.id].depth <= 2)
            .map(|g| (g.id, roles[&g.id].depth))
            .collect();
        let Some(preset) = crate::presets::preset("Snow") else {
            return;
        };
        for (id, depth) in on {
            // A model that is full goes without.
            let Ok(new) = self.add(Kind::Shell, "Snow", id) else {
                return;
            };
            if let Some(g) = self.generator_mut(new) {
                preset.apply(g);
                g.seed = 0;
                g.set_number("cover", 0.25 + 0.55 * snow);
                g.set_number("thickness", 0.05 * snow / depth as f32);
                g.set_number("detail", 0.6);
            }
        }
    }
}

/// Whether it comes and goes with the seasons.
fn is_green(kind: Kind) -> bool {
    matches!(kind, Kind::Leaf | Kind::Frond | Kind::Blob | Kind::Canopy)
}

/// Lays a grey veil over the whole surface of a material.
fn fade(m: &mut Material, dead: f32) {
    let output = m.output().id;
    let from = m.output().input("layer");
    let (Some(from), Ok(veil)) = (from, m.add(Step::Adjust)) else {
        return;
    };
    if let Some(n) = m.node_mut(veil) {
        n.set("colorful", Value::Number(1. - 0.85 * dead));
        n.set("light", Value::Number(1. - 0.12 * dead));
    }
    // Both exist, so neither can fail.
    let _ = m.connect(veil, "layer", Some(from));
    let _ = m.connect(output, "layer", Some(veil));
}

/// What the years do to any part.
fn grow_old(g: &mut Generator, role: Role, life: Life, woody: bool) {
    let (young, old) = ((1. - life.age).max(0.), (life.age - 1.).max(0.));
    if young > 0. {
        // Leaves of a small tree are nearly as large as those of a large one, so it has fewer.
        let back = libm::powf(life.size(), if woody { -0.62 } else { -0.3 });
        match g.kind {
            Kind::Branch => {
                times(g, "ridges", 1. - young);
                times(g, "flare", 1. - 0.7 * young);
                times(g, "reach", 1. - 0.85 * young);
                times(g, "root_height", 1. - 0.8 * young);
                if role.depth == 1 {
                    times(g, "radius", 1. - 0.7 * young);
                } else {
                    denser(g, 1. - 0.45 * young);
                    if role.depth == 2 && !role.twig {
                        times(g, "length", 1. - 0.35 * young);
                    }
                    if role.twig {
                        times(g, "length", libm::powf(back, 0.6));
                        denser(g, libm::powf(back, -0.6));
                    }
                }
                // Dead stubs come later.
                if woody && !role.green && role.depth > 1 {
                    thin(g, young * 1.6);
                }
            }
            Kind::Leaf => {
                times(g, "size", back);
                denser(g, 1. / back);
            }
            Kind::Knot | Kind::Fin | Kind::Cap => thin(g, young * 2.),
            Kind::Shell => times(g, "cover", (1. - 1.3 * young).max(0.)),
            _ => {}
        }
    }
    if old > 0. && woody {
        match g.kind {
            Kind::Branch if role.depth == 1 => {
                times(g, "radius", 1. + 0.55 * old);
                for limb in &mut g.drawn {
                    for p in &mut limb.points {
                        p[3] = (p[3] * (1. + 0.4 * old)).min(10.);
                    }
                }
            }
            Kind::Branch => {
                times(g, "gnarl", 1. + old);
                times(g, "zigzag", 1. + old);
                thin(g, old * if role.twig { 0.4 } else { 0.16 });
            }
            Kind::Shell => times(g, "cover", 1. + 0.5 * old),
            Kind::Leaf => thin(g, 0.25 * old),
            _ => {}
        }
    }
}

/// What ill health does to branches.
fn wither(g: &mut Generator, role: Role, life: Life, woody: bool) {
    let ill = 1. - life.health;
    let color = seen(g);
    if !woody {
        // Stalks of grass and flowers turn with their leaves.
        let straw = match (life.season, role.green) {
            (Season::Autumn, true) => 0.5,
            (Season::Winter, true) => 0.9,
            _ => 0.,
        };
        let straw = f32::max(straw, ill);
        if straw > 0. {
            dye(g, mix(color, STRAW, straw));
            if role.depth == 1 {
                g.set_number("gravity", g.number("gravity") + 0.45 * straw);
                times(g, "length", 1. - 0.2 * straw);
            }
        }
        return;
    }
    if ill <= 0. {
        return;
    }
    dye(g, mix(color, DEAD_BARK, 0.8 * ill));
    if role.depth > 1 && role.green {
        // The finest go first.
        thin(g, ill * ill * if role.twig { 0.62 } else { 0.22 });
        if g.drawn.is_empty() {
            let broken = g.number("broken");
            g.set_number("broken", broken + (0.65 - broken).max(0.) * ill);
        }
        times(g, "gnarl", 1. + 0.4 * ill);
        if role.frond {
            // Dry fronds hang down along the trunk.
            g.set_number("gravity", g.number("gravity") + 0.9 * ill);
        }
        if ill >= 1. {
            // Without leaves, a picture would be a ribbon. Bare twigs are drawn as they are, but
            // few have small ones left, and all are simple, as there are many.
            if role.pictured {
                thin(g, 0.72);
            }
            if role.pictured || g.choice("cards") != "never" {
                times(g, "detail", 0.3);
                g.set_number("sides", 3.);
            }
            g.set_choice("cards", "never");
        }
    }
}

/// What the season and the health do to leaves, blossoms and fruit.
fn turn(g: &mut Generator, life: Life, woody: bool) {
    use Season::{Any, Autumn, Spring, Summer, Winter};
    let (cycle, season) = (g.choice("cycle").to_owned(), life.season);
    let ill = 1. - life.health;
    let there = match cycle.as_str() {
        "leaf" => season != Winter,
        "blossom" => matches!(season, Any | Spring),
        "late" => matches!(season, Summer | Autumn),
        "fruit" => matches!(season, Any | Summer | Autumn),
        _ => true,
    };
    if !there {
        g.hidden = true;
        return;
    }
    if cycle == "late" {
        // They are there now, so nobody has to ask for the season again.
        g.set_choice("cycle", "leaf");
    }
    let mut color = seen(g);
    let before = color;
    // Leaves that are red as made are green in spring and summer.
    let is_green = color[1] > color[0] && color[1] > color[2];
    let grass = if is_green {
        color
    } else {
        g.color("summer").map(f32::from)
    };
    match (season, cycle.as_str()) {
        (Spring, "leaf") => {
            times(g, "size", 0.72);
            color = mix(grass, FRESH, 0.5);
        }
        (Spring, "evergreen" | "straw") => color = mix(color, FRESH, 0.2),
        (Summer, "leaf" | "late") => color = grass,
        (Autumn, "leaf" | "late") => {
            color = g.color("autumn").map(f32::from);
            g.set_number("tones", g.number("tones").max(0.55));
            thin(g, 0.2);
        }
        (Autumn, "straw") => color = mix(color, STRAW, 0.55),
        (Winter, "evergreen") => color = mix(color, COLD, 0.25),
        (Winter, "straw") => {
            color = mix(color, STRAW, 0.92);
            times(g, "size", 0.8);
        }
        _ => {}
    }
    if ill > 0. {
        color = mix(color, WITHERED, ill * 0.9);
        if woody && life.health <= 0. && g.kind != Kind::Frond || cycle == "fruit" && ill > 0.3 {
            g.hidden = true;
            return;
        }
        if woody {
            thin(g, if g.kind == Kind::Frond { 0. } else { ill });
            if g.kind == Kind::Canopy || g.kind == Kind::Blob {
                times(g, "size", 1. - 0.45 * ill);
            }
        }
        let droop = g.number("droop");
        g.set_number("droop", droop + 45. * ill);
    }
    if life.snow > 0. {
        let share = if woody { 0.6 } else { 0.35 };
        color = mix(color, SNOW, share * life.snow);
    }
    if color != before {
        dye(g, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::EXAMPLES;

    fn times_of_life() -> impl Iterator<Item = Life> {
        STAGES.iter().flat_map(|s| {
            Season::ALL.map(|season| Life {
                age: s.age,
                health: s.health,
                season,
                snow: if season == Season::Winter { 0.7 } else { 0. },
            })
        })
    }
    fn example(name: &str, life: Life) -> Model {
        let e = EXAMPLES.iter().find(|e| e.name == name).unwrap();
        let mut m = (e.model)();
        m.life = life;
        m
    }

    /// Whoever calls it first, the next one finds nothing to do, and the result is a model
    /// like any other.
    #[test]
    fn a_life_is_lived_once() {
        for e in &EXAMPLES {
            let made = (e.model)();
            for life in times_of_life() {
                let mut m = made.clone();
                m.life = life;
                let lived = m.lived().into_owned();
                assert_eq!(lived.life, Life::default());
                assert!(*lived.lived() == lived, "{} {life:?}", e.name);
                let ids = |m: &Model| -> Vec<_> { m.generators().iter().map(|g| g.id).collect() };
                assert!(ids(&lived).starts_with(&ids(&made)), "they keep places");
                let again = Model::from_json(&lived.to_json());
                assert_eq!(again.as_ref(), Ok(&lived), "{} {life:?}", e.name);
            }
        }
    }

    #[test]
    fn a_life_is_saved() {
        let life = Life {
            age: 1.4,
            health: 0.5,
            season: Season::Autumn,
            snow: 0.25,
        };
        let m = example("Oak", life);
        assert_eq!(Model::from_json(&m.to_json()).unwrap().life, life);
        // Files of plants as they were made do not speak of it.
        assert!(!example("Oak", Life::default()).to_json().contains("health"));
        for wrong in ["9.0", "-1.0"] {
            let text = m.to_json().replace("1.4", wrong);
            assert!(Model::from_json(&text).is_err(), "{wrong}");
        }
    }

    #[test]
    fn leaves_follow_the_seasons() {
        let shown = |name, part: &str, season| {
            let life = Life {
                season,
                ..Life::default()
            };
            let m = example(name, life).lived().into_owned();
            let g = m.generators().iter().find(|g| g.name == part).unwrap();
            (!g.hidden).then(|| seen(g))
        };
        let green = |c: Rgb| c[1] > c[0] && c[1] > c[2];
        use Season::{Any, Autumn, Spring, Summer, Winter};
        assert_eq!(shown("Red maple", "Leaves", Winter), None);
        for (season, is_green) in [
            (Any, false),
            (Spring, true),
            (Summer, true),
            (Autumn, false),
        ] {
            let color = shown("Red maple", "Leaves", season).unwrap();
            assert_eq!(green(color), is_green, "{season:?} {color:?}");
        }
        assert!(green(shown("Fir", "Needles", Winter).unwrap()));
        assert!(shown("Sakura", "Blossoms", Spring).is_some());
        assert!(shown("Sakura", "Blossoms", Summer).is_none());
        assert!(shown("Sakura", "Summer leaves", Summer).is_some());
        assert!(shown("Sakura", "Summer leaves", Any).is_none());
        assert!(shown("Berry bush", "Berries", Spring).is_none());
    }
}
