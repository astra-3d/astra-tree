//! Grows the skeleton of a plant from its model.
//!
//! # Owns
//!
//! - Where parts are, which way they grow, how long and how thick they become.
//! - Chance: every random number is looked up by the part and the property that ask for it.
//!   Changing one setting never changes the random numbers of another.
//!
//! # Does not own
//!
//! Triangles, which `tree-mesh` makes, so a skeleton is the same at every quality.
//!
//! # Conventions
//!
//! Metres, right-handed, Y up, as in glTF. The same model gives the same bits on every
//! system: the functions come from `libm`, and nothing depends on the order of threads.

pub mod chance;
mod grow;
pub mod trace;

use std::collections::BTreeMap;

pub use glam::{Mat3, Quat, Vec2, Vec3};
pub use grow::{Limits, grow, stamped};

/// A plant before it has a surface.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plant {
    /// Every part, in the order of the generators that made them.
    pub parts: Vec<Part>,
    /// The points of all branches. A branch owns a range of them.
    pub points: Vec<Point>,
    /// The colours that were brushed on parts, by their place in `parts`: red, green, blue, and
    /// how much they cover.
    pub stains: BTreeMap<u32, [u8; 4]>,
    /// How many parts the brush added to a branch, or took away if it is negative, by the place
    /// of the branch in `parts`. Others are not in it.
    pub changed: BTreeMap<u32, i32>,
    /// Growing stopped at a limit, so parts are missing.
    pub cut: bool,
}
impl Plant {
    /// The points of a branch, from base to tip. Other parts have none.
    pub fn spine(&self, part: &Part) -> &[Point] {
        match part.shape {
            Shape::Branch(b) => &self.points[b.first as usize..][..b.count as usize],
            _ => &[],
        }
    }
}

/// One branch, one leaf and so on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// The place of its generator in the model.
    pub generator: u32,
    /// The branch it grows on, if it does not grow from the ground.
    pub parent: Option<u32>,
    /// Its name. The same part keeps it while settings change, unless parts before it on the
    /// same parent appear or disappear.
    pub key: u64,
    /// Where on its parent it is, from 0 at the base to 1 at the tip.
    pub place: f32,
    /// When it swings in the wind, from 0 to 1. Parts that hang together share it.
    pub phase: f32,
    /// What it is.
    pub shape: Shape,
}

/// What a part is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A trunk, bough, twig, root or vine.
    Branch(Branch),
    /// A blade along its parent.
    Frond(Frond),
    /// A leaf.
    Leaf(Leaf),
    /// A rounded mass.
    Blob(Blob),
    /// One closed shape around its parent.
    Canopy(Canopy),
    /// What closes the end of its parent.
    Cap,
    /// A swelling, scar or hole in the bark of its parent.
    Knot(Mark),
    /// A cover on the bark of its parent, from one place to another, both from 0 to 1.
    Shell([f32; 2]),
    /// Something thin that stands off the bark of its parent.
    Fin(Mark),
    /// A place for others to grow on, which is not seen.
    Zone(Zone),
    /// A mesh from a file.
    Mesh(Item),
}

/// The shape of a branch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Branch {
    /// Its range in [`Plant::points`].
    pub first: u32,
    /// How many points it has. They are evenly spaced, or nearly so on a vine.
    pub count: u32,
    /// From base to tip.
    pub length: f32,
    /// At the base, without the flare.
    pub radius: f32,
    /// How many ridges run up from its base.
    pub ridges: u32,
    /// Its end is missing, so its last ring is an open wound.
    pub broken: bool,
}

/// A point in the middle of a branch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Its place.
    pub position: Vec3,
    /// Turns Z into the direction in which the branch grows, without twisting along the way.
    pub rotation: Quat,
    /// Of the branch at this point.
    pub radius: f32,
    /// How deep the ridges are here, as a share of the radius.
    pub ridge: f32,
    /// How far this place moves with its branch at full wind, in metres.
    pub swing: f32,
}

/// The shape of a leaf.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaf {
    /// Where it starts.
    pub position: Vec3,
    /// Turns Z into the direction from its base to its tip, and Y into its upper side.
    pub rotation: Quat,
    /// Width and length.
    pub size: Vec2,
    /// How far both halves are folded up, in radians.
    pub fold: f32,
    /// How far it bends down from base to tip, in radians.
    pub droop: f32,
    /// How far its branch moves here at full wind, in metres.
    pub swing: f32,
}

/// The shape of a frond.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frond {
    /// Where on its parent it starts and ends, from 0 to 1.
    pub range: [f32; 2],
    /// At the widest place, from edge to edge.
    pub width: f32,
    /// Turn around the parent in radians.
    pub roll: f32,
}

/// A disc or ring, flat or like a dome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    /// Its middle.
    pub position: Vec3,
    /// Z is the way that parts on it point.
    pub rotation: Quat,
    /// To its rim.
    pub radius: f32,
    /// The part of the radius that is empty in the middle.
    pub hole: f32,
    /// Height of the middle over the rim, compared to the radius.
    pub dome: f32,
    /// How much chance there is in where parts stand on it, from 0 to 1.
    pub scatter: f32,
    /// How far it sways, in metres.
    pub swing: f32,
}

/// Where a mesh from a file goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    /// Its origin.
    pub position: Vec3,
    /// Z is up in the file.
    pub rotation: Quat,
    /// The length of its longest side.
    pub size: f32,
    /// How far it sways, in metres.
    pub swing: f32,
}

/// Something on the bark of a branch, at the place of its part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    /// Angle around the parent, in radians.
    pub around: f32,
    /// Width, and length along the parent.
    pub size: Vec2,
    /// How far it is turned on the bark, in radians.
    pub roll: f32,
}

/// A shape around a branch and what grows on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canopy {
    /// Where on its parent it starts and ends, from 0 to 1.
    pub range: [f32; 2],
    /// How far it reaches from the wood, in metres.
    pub size: f32,
}

/// The shape of a blob.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blob {
    /// Its middle.
    pub position: Vec3,
    /// Turns Z into the direction of its height.
    pub rotation: Quat,
    /// Width, depth and height.
    pub size: Vec3,
    /// How far its branch moves here at full wind, in metres.
    pub swing: f32,
}
