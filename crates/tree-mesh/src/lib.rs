//! Turns the skeleton of a plant into triangles.
//!
//! # Owns
//!
//! - Bark with what sits on it, leaves, fronds and blobs, from a few triangles to those of
//!   a film.
//! - Cards: branches that are drawn into a picture, which a few triangles then show.
//! - What every corner knows: its colour, how much light gets there, how the wind moves it.
//! - [`Quality`]. The skeleton is the same at all of them, so a plant keeps its shape.
//!
//! # Does not own
//!
//! File formats and the drawing of the window.

mod atlas;
mod bark;
mod blob;
mod blocks;
mod build;
mod canopy;
mod cap;
mod card;
mod collar;
mod fin;
mod foliage;
mod graph;
mod hollow;
mod knot;
mod leaf;
mod noise;
mod own;
mod paint;
mod preview;
mod sculpt;
mod shade;
mod shell;
mod skin;

pub use atlas::Atlas;
pub use build::{MAX_VERTICES, locate, mesh};
pub use preview::{Preview, previews};
use tree_texture::Photo;

/// A corner of a triangle.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex {
    /// In metres, Y up.
    pub position: [f32; 3],
    /// Of length 1, outwards.
    pub normal: [f32; 3],
    /// Bark repeats every 1. A leaf fills 0 to 1. Cards show a part of [`Mesh::atlas`] or of their texture. The
    /// second number grows upwards.
    pub uv: [f32; 2],
    /// Red, green and blue in sRGB, then how much light from the sky gets here.
    pub color: [u8; 4],
    /// How far the wind moves it at full strength, in metres: with the whole plant, with its
    /// branch, and by itself. Then when its branch swings, from 0 to 1.
    /// The third one is negative where bark ends: only what is higher in its picture is there.
    pub wind: [f32; 4],
    /// For cards that face the viewer: how far to the right and up of the middle of its card
    /// this is, in metres. The card lies along X and Y as if seen from Z, so what does not know
    /// about this shows a card that stands still. Zero for all others.
    pub turn: [f32; 2],
}

/// What a surface is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Surface {
    /// Closed, seen from outside.
    Bark,
    /// Closed as well, but no bark: moss, mushrooms, canopies, cubes, and meshes from files.
    Solid,
    /// Thin, seen from both sides.
    Leaf,
    /// Flat pictures from [`Mesh::atlas`], partly transparent.
    Card,
}
impl Surface {
    /// Every surface.
    pub const ALL: [Self; 4] = [Self::Bark, Self::Solid, Self::Leaf, Self::Card];
    /// Whether it lets light through and is seen from both sides.
    pub fn is_thin(self) -> bool {
        matches!(self, Self::Leaf | Self::Card)
    }
    /// Its name, which materials in files get.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bark => "Bark",
            Self::Solid => "Solid",
            Self::Leaf => "Leaves",
            Self::Card => "Cards",
        }
    }
}

/// Triangles that one generator made of one thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// The place of the generator in the model.
    pub generator: u32,
    /// What it is made of.
    pub surface: Surface,
    /// The texture it has, or nothing. Cards without one show [`Mesh::atlas`].
    pub texture: Option<Photo>,
    /// Its range in [`Mesh::indices`].
    pub indices: std::ops::Range<u32>,
}
impl Section {
    /// The same range for slices.
    pub fn range(&self) -> std::ops::Range<usize> {
        self.indices.start as usize..self.indices.end as usize
    }
}

/// A plant as triangles, counter-clockwise from outside.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    /// All corners.
    pub vertices: Vec<Vertex>,
    /// Three for each triangle.
    pub indices: Vec<u32>,
    /// In the order of the generators in the model, of which some have two: bark and wood. For
    /// [`Quality::Billboard`] a single one.
    pub sections: Vec<Section>,
    /// The lowest and the highest corner of the box around it. Zero if it is empty.
    pub bounds: [[f32; 3]; 2],
    /// The pictures of its cards, if it has cards.
    pub atlas: Option<Atlas>,
    /// Triangles are missing, as there would have been more than [`MAX_VERTICES`] corners.
    pub cut: bool,
}
impl Mesh {
    /// The number of triangles.
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }
}

/// How many triangles a plant may take. Games use several of them, by distance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Quality {
    /// Two pictures of the whole plant that cross each other.
    Billboard,
    /// For plants far away.
    Low,
    /// For plants at some distance.
    Medium,
    /// For plants nearby.
    #[default]
    High,
    /// For film, or a single tree that everybody looks at.
    Cinematic,
}
impl Quality {
    /// From coarse to fine.
    pub const ALL: [Self; 5] = [
        Self::Billboard,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::Cinematic,
    ];
    /// The ones for a game, from near to far.
    pub const LEVELS: [Self; 4] = [Self::High, Self::Medium, Self::Low, Self::Billboard];
    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Billboard => "Billboard",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Cinematic => "Cinematic",
        }
    }
    /// How far a mesh may leave the skeleton.
    fn slack(self) -> f32 {
        match self {
            Self::Billboard | Self::Low => 12.,
            Self::Medium => 4.5,
            Self::High => 2.2,
            Self::Cinematic => 0.25,
        }
    }
    /// The share of sides that a branch keeps.
    fn sides(self) -> f32 {
        match self {
            Self::Billboard | Self::Low => 0.4,
            Self::Medium => 0.8,
            Self::High => 1.,
            Self::Cinematic => 1.75,
        }
    }
    /// The share of leaves that stay. They grow to cover the same area.
    fn leaves(self) -> f32 {
        match self {
            Self::Billboard | Self::Medium => 0.75,
            Self::Low => 0.4,
            Self::High | Self::Cinematic => 1.,
        }
    }
    /// How much finer than High, in halvings of the length of an edge.
    fn rounds(self) -> i32 {
        match self {
            Self::Billboard | Self::Low => -2,
            Self::Medium => -1,
            Self::High => 0,
            Self::Cinematic => 1,
        }
    }
    /// Width and height of the pictures of all cards together. All levels of a game have the
    /// same ones, so nothing gets blurred with the distance, and files hold them once.
    fn atlas(self) -> usize {
        match self {
            Self::Billboard => 1024,
            _ => 2048,
        }
    }
}
