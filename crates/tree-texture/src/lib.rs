//! Pictures of bark and leaves: those that come with the program, and those of people.
//!
//! # Owns
//!
//! - The files, from ambientCG and Poly Haven (CC0) or drawn by `tools`; `files/README.md` says which.
//! - Reading pictures that people bring along ([`shrink`], [`Texture::own`]).
//! - What a mesh, a viewer and an export have to know about them.
//!
//! # Does not own
//!
//! Which part of a plant has which texture: `tree-model` has the names, `tree-mesh` the places.
//!
//! # Colours
//!
//! Pictures are divided by their mean colour, so a plant can have the colour of the photo or
//! any other. What is seen is the colour of a corner × the picture ÷ [`Texture::level`], in
//! light, not in sRGB.

mod own;

pub use own::shrink;

use std::borrow::Cow;
use std::ops::Deref;
use std::sync::{Arc, OnceLock};
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};

/// Pixels along each side of the pictures that come with the program or from people.
pub const SIZE: usize = 1024;
/// Leaves along each side of a picture of leaves. The stalk of each is at the bottom.
pub const LEAVES: usize = 2;

/// Faces of cubes along each side of a picture of them.
pub const FACES: usize = 8;

/// A scan of bark that repeats over a larger picture, for whoever looks from close by.
#[derive(Clone, Copy)]
pub struct Grain {
    /// Bark that repeats, larger than what is taken from it.
    pub scan: &'static Texture,
    /// How often it repeats across the picture, and up.
    pub repeats: [f32; 2],
}
/// A picture with its normals.
pub struct Texture {
    /// What settings call it.
    pub name: Cow<'static, str>,
    /// Leaves with nothing around them, or bark that repeats.
    pub leaf: bool,
    /// The colour that the photo has on average, in sRGB.
    pub mean: [u8; 3],
    /// How bright the mean is in the picture, from 0 to 1.
    pub level: f32,
    /// Width compared to the height, of a leaf or of a picture of bark.
    pub wide: f32,
    /// How deep bark is, from its lowest to its highest, compared to the width of the
    /// picture. None if a mesh has that depth already.
    pub deep: f32,
    /// A scan for what is too fine for the picture.
    pub grain: Option<Grain>,
    side: usize,
    source: Source,
    pixels: OnceLock<Vec<Vec<[u8; 4]>>>,
    bumps: OnceLock<Vec<[u8; 4]>>,
}

enum Source {
    Files {
        /// A JPEG for bark, a PNG with transparency for leaves.
        color: &'static [u8],
        /// Normals as a JPEG: to the right, up and out.
        normal: &'static [u8],
        /// Light that gets there, roughness and height, for what is no leaf.
        surface: Option<&'static [u8]>,
    },
    Own {
        color: Vec<[u8; 4]>,
        normal: Vec<[u8; 4]>,
        surface: Option<Vec<[u8; 4]>>,
    },
}

/// A texture that many things can hold.
#[derive(Clone)]
pub enum Photo {
    /// One that comes with the program.
    Bundled(&'static Texture),
    /// One of a model.
    Own(Arc<Texture>),
}
impl Deref for Photo {
    type Target = Texture;
    fn deref(&self) -> &Texture {
        match self {
            Self::Bundled(t) => t,
            Self::Own(t) => t,
        }
    }
}
impl PartialEq for Photo {
    fn eq(&self, other: &Self) -> bool {
        if std::ptr::eq(&raw const **self, &raw const **other) {
            return true;
        }
        match (&self.source, &other.source) {
            (
                Source::Own {
                    color: a,
                    normal: n,
                    surface: s,
                },
                Source::Own {
                    color: b,
                    normal: m,
                    surface: t,
                },
            ) => {
                let same = self.name == other.name && self.mean == other.mean;
                same && a == b && n == m && s == t
            }
            _ => false,
        }
    }
}
impl Eq for Photo {}
impl std::fmt::Debug for Photo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Photo({:?})", self.name)
    }
}

macro_rules! texture {
    ($name:literal, $file:literal, $end:literal, $mean:expr, $level:literal, $wide:literal) => {
        texture!($name, $file, $end, $mean, $level, $wide, SIZE)
    };
    ($name:literal, $file:literal, $end:literal, $mean:expr, $level:literal, $wide:literal, $side:expr) => {
        Texture {
            name: Cow::Borrowed($name),
            leaf: $wide < 1.,
            mean: $mean,
            level: $level,
            wide: $wide,
            deep: 0.,
            grain: None,
            side: $side,
            source: Source::Files {
                color: include_bytes!(concat!("../files/", $file, ".", $end)),
                normal: include_bytes!(concat!("../files/", $file, "_normal.jpg")),
                surface: None,
            },
            pixels: OnceLock::new(),
            bumps: OnceLock::new(),
        }
    };
}
/// Bark that was scanned with its height.
macro_rules! scan {
    ($name:literal, $side:expr, $mean:expr, $level:literal, $deep:literal) => {
        Texture {
            name: Cow::Borrowed($name),
            leaf: false,
            mean: $mean,
            level: $level,
            wide: 1.,
            deep: $deep,
            grain: None,
            side: $side,
            source: Source::Files {
                color: include_bytes!(concat!("../files/", $name, ".jpg")),
                normal: include_bytes!(concat!("../files/", $name, "_normal.jpg")),
                surface: Some(include_bytes!(concat!("../files/", $name, "_surface.jpg"))),
            },
            pixels: OnceLock::new(),
            bumps: OnceLock::new(),
        }
    };
}

/// All of them.
pub static ALL: [Texture; 23] = [
    scan!("furrowed", SIZE, [0x84, 0x82, 0x7D], 0.3068, 0.0027),
    scan!("plated", SIZE, [0x93, 0x88, 0x81], 0.3644, 0.0575),
    scan!("scaly", SIZE, [0x75, 0x63, 0x4F], 0.3205, 0.0034),
    scan!("ridged", SIZE, [0x82, 0x73, 0x4E], 0.2856, 0.0110),
    scan!("smooth", SIZE, [0x9A, 0x97, 0x81], 0.3317, 0.0205),
    scan!("patchy", SIZE, [0xCC, 0xCA, 0xAD], 0.5763, 0.0212),
    scan!("craggy", 2 * SIZE, [0x7F, 0x72, 0x66], 0.2981, 0.0129),
    scan!("weathered", 2 * SIZE, [0x5A, 0x4F, 0x3C], 0.1805, 0.0057),
    scan!("cherry", 2 * SIZE, [0x7B, 0x68, 0x58], 0.3441, 0.0052),
    scan!("pine", 2 * SIZE, [0x65, 0x52, 0x40], 0.2562, 0.0081),
    scan!("moss", SIZE, [0x39, 0x4E, 0x12], 0.1795, 0.0129),
    texture!("oak", "oak", "png", [0x98, 0xB8, 0x50], 0.3191, 0.655),
    texture!(
        "dry oak",
        "dry_oak",
        "png",
        [0xB1, 0x83, 0x57],
        0.4879,
        0.483
    ),
    texture!("maple", "maple", "png", [0xA7, 0x9C, 0x19], 0.1009, 0.812),
    texture!("ivy", "ivy", "png", [0x68, 0x95, 0x15], 0.3053, 0.961),
    texture!("round", "round", "png", [0x76, 0x97, 0x48], 0.3041, 0.730),
    texture!(
        "toothed",
        "toothed",
        "png",
        [0x70, 0x7B, 0x4A],
        0.4380,
        0.437
    ),
    texture!("long", "long", "png", [0x7C, 0xA6, 0x4C], 0.1855, 0.423),
    texture!("spray", "spray", "png", [0x49, 0x6E, 0x38], 0.2322, 0.398),
    texture!(
        "blossom",
        "blossom",
        "png",
        [0xD6, 0xB5, 0xBA],
        0.5695,
        0.916,
        2 * SIZE
    ),
    texture!(
        "needles",
        "needles",
        "png",
        [0x4A, 0x55, 0x2B],
        0.1562,
        0.955,
        2 * SIZE
    ),
    // Faces of cubes, FACES along each side.
    texture!(
        "block wood",
        "block_wood",
        "jpg",
        [0x80, 0x80, 0x80],
        0.6422,
        1.
    ),
    texture!(
        "block leaves",
        "block_leaves",
        "jpg",
        [0x80, 0x80, 0x80],
        0.6036,
        1.
    ),
];

/// The bundled texture with this name. `None` also for the names that mean no texture.
pub fn find(name: &str) -> Option<Photo> {
    ALL.iter().find(|t| t.name == name).map(Photo::Bundled)
}

impl Texture {
    /// Pixels along each side of its pictures. Those of slender trunks are higher than wide.
    pub fn side(&self) -> usize {
        self.side
    }
    /// Its colours in sRGB, in rows from the top.
    pub fn color_pixels(&self) -> Vec<[u8; 4]> {
        match (&self.source, self.pixels().first()) {
            (Source::Own { color, .. }, _) | (_, Some(color)) => color.clone(),
            (Source::Files { color, .. }, None) => unpack(color),
        }
    }
    /// Its normals, in rows from the top.
    pub fn normal_pixels(&self) -> Vec<[u8; 4]> {
        match &self.source {
            Source::Own { normal, .. } => normal.clone(),
            Source::Files { normal, .. } => unpack(normal),
        }
    }
    /// The light that gets to a place, the roughness, nothing and the height, in rows from the
    /// top. The first three are what engines take. Leaves have none.
    pub fn surface_pixels(&self) -> Option<Vec<[u8; 4]>> {
        match &self.source {
            Source::Own { surface, .. } => surface.clone(),
            Source::Files { surface, .. } => {
                let pixels = unpack((*surface)?);
                Some(pixels.iter().map(|p| [p[0], p[1], 0, p[2]]).collect())
            }
        }
    }
    /// The same as [`Texture::normal_pixels`], kept for drawing it often.
    pub fn bumps(&self) -> &[[u8; 4]] {
        self.bumps.get_or_init(|| self.normal_pixels())
    }
    /// Its normals as the JPEG that they come in, if they do.
    pub fn normal_file(&self) -> Option<&'static [u8]> {
        match self.source {
            Source::Files { normal, .. } => Some(normal),
            Source::Own { .. } => None,
        }
    }
    /// The pixels of a picture of leaves, in rows from the top: first at full size, then at
    /// half of the size before. Bark gives nothing.
    pub fn pixels(&self) -> &[Vec<[u8; 4]>] {
        self.pixels.get_or_init(|| {
            if !self.leaf {
                return Vec::new();
            }
            let mut levels = vec![match &self.source {
                Source::Own { color, .. } => color.clone(),
                Source::Files { color, .. } => unpack(color),
            }];
            let mut side = self.side;
            while side > 8 {
                let last = &levels[levels.len() - 1];
                let half = side / 2;
                let next = (0..half * half).map(|i| {
                    let (x, y) = (i % half * 2, i / half * 2);
                    let four = [(0, 0), (1, 0), (0, 1), (1, 1)]
                        .map(|(i, j)| last[(y + j) * side + x + i].map(u32::from));
                    let full: u32 = four.iter().map(|p| p[3]).sum();
                    let mean = |c: usize| {
                        let weighed: u32 = four.iter().map(|p| p[c] * p[3]).sum();
                        let plain: u32 = four.iter().map(|p| p[c]).sum();
                        weighed.checked_div(full).unwrap_or(plain / 4)
                    };
                    [mean(0), mean(1), mean(2), full / 4].map(|v| v as u8)
                });
                let next = next.collect();
                levels.push(next);
                side = half;
            }
            levels
        })
    }
}

/// Reads a picture that comes with a program, a PNG or a JPEG, row by row.
///
/// # Panics
///
/// If the file is damaged. Tests check the ones that are bundled.
pub fn unpack(file: &[u8]) -> Vec<[u8; 4]> {
    let good = "bundled pictures are sound";
    if file.starts_with(&[0xFF, 0xD8]) {
        let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
        let mut decoder = JpegDecoder::new_with_options(ZCursor::new(file), options);
        return decoder.decode().expect(good).as_chunks::<4>().0.to_vec();
    }
    let mut reader = png::Decoder::new(std::io::Cursor::new(file))
        .read_info()
        .expect(good);
    let mut pixels = vec![0; reader.output_buffer_size().expect(good)];
    reader.next_frame(&mut pixels).expect(good);
    pixels.as_chunks::<4>().0.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_what_they_should_be() {
        for t in &ALL {
            let Source::Files {
                color,
                normal,
                surface,
            } = t.source
            else {
                panic!("all of them are bundled");
            };
            assert!(normal.starts_with(&[0xFF, 0xD8]), "{}", t.name);
            let all = t.side() * t.side();
            assert_eq!(t.normal_pixels().len(), all, "{}", t.name);
            assert_eq!(t.color_pixels().len(), all, "{}", t.name);
            assert_eq!(surface.is_some(), t.deep > 0., "{}", t.name);
            assert!(t.surface_pixels().is_none_or(|p| p.len() == all));
            assert!((0.05..=1.).contains(&t.level) && t.wide > 0.);
            assert_eq!(ALL.iter().filter(|o| o.name == t.name).count(), 1);
            if !t.leaf {
                assert!(color.starts_with(&[0xFF, 0xD8]), "{}", t.name);
                assert!(t.pixels().is_empty());
                continue;
            }
            let pixels = &t.pixels()[0];
            let side = t.side();
            assert_eq!(pixels.len(), side * side, "{}", t.name);
            // A leaf in every cell, and nothing at its edges.
            let half = side / LEAVES;
            for cell in 0..LEAVES * LEAVES {
                let at = |x: usize, y: usize| {
                    pixels[(cell / LEAVES * half + y) * side + cell % LEAVES * half + x][3]
                };
                let full = (0..half * half).filter(|i| at(i % half, i / half) > 128);
                assert!(full.count() * 12 > half * half, "{} {cell}", t.name);
                let last = t.pixels().last().map(Vec::len);
                assert_eq!(last, Some(64), "{}", t.name);
                let edge = (0..half)
                    .all(|i| [at(i, 0), at(i, half - 1), at(0, i), at(half - 1, i)] == [0; 4]);
                assert!(edge, "{} {cell}", t.name);
            }
        }
    }
}
