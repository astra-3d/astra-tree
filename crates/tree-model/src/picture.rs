//! Pictures that people bring along for bark and leaves.
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};
use tree_texture::{Photo, Texture};

/// The most different pictures in one model. Each takes some megabytes of memory.
pub const MAX_PICTURES: usize = 32;

/// A picture from a file, which is a part of the model from then on. Copies share it, so
/// that steps to undo take no room.
#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "Text", into = "Text")]
pub struct Picture(Arc<Inner>);
struct Inner {
    name: String,
    leaf: bool,
    file: Vec<u8>,
    /// Made when it is needed first, as a file can ask for more than there is memory.
    photo: OnceLock<Result<Photo, String>>,
}

/// How files hold a picture.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    name: String,
    /// Whether it is a leaf, or bark.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    leaf: bool,
    /// In base 64.
    png: String,
}
impl From<Picture> for Text {
    fn from(p: Picture) -> Self {
        Self {
            name: p.0.name.clone(),
            leaf: p.0.leaf,
            png: STANDARD.encode(&p.0.file),
        }
    }
}
impl TryFrom<Text> for Picture {
    type Error = String;
    fn try_from(text: Text) -> Result<Self, String> {
        let file = STANDARD.decode(&text.png);
        let file = file.map_err(|_| "a picture in it is damaged")?;
        Ok(Self::of(text.name, text.leaf, file))
    }
}
impl PartialEq for Picture {
    fn eq(&self, other: &Self) -> bool {
        let all = |p: &Self| (p.0.name.clone(), p.0.leaf);
        Arc::ptr_eq(&self.0, &other.0) || all(self) == all(other) && self.0.file == other.0.file
    }
}
impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Picture({:?}, {} bytes)", self.0.name, self.0.file.len())
    }
}

impl Picture {
    fn of(name: String, leaf: bool, file: Vec<u8>) -> Self {
        Self(Arc::new(Inner {
            name,
            leaf,
            file,
            photo: OnceLock::new(),
        }))
    }
    /// Reads a PNG or JPEG. A leaf has to be a PNG with nothing around it. Large ones are made
    /// smaller, and only the pixels are kept.
    pub fn read(name: &str, leaf: bool, file: &[u8]) -> Result<Self, String> {
        let name = name.chars().take(80).collect();
        let picture = Self::of(name, leaf, tree_texture::shrink(file, leaf)?);
        picture.photo()?;
        Ok(picture)
    }
    /// Whether both are one in memory.
    pub(crate) fn is(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
    /// The name of its file, for people.
    pub fn name(&self) -> &str {
        &self.0.name
    }
    /// Whether it is a leaf, or bark.
    pub fn is_leaf(&self) -> bool {
        self.0.leaf
    }
    /// The texture that was made from it.
    pub fn photo(&self) -> Result<Photo, String> {
        let make = || {
            let stem = self.0.name.rsplit_once('.').map_or(&*self.0.name, |n| n.0);
            let texture = Texture::own(stem, self.0.leaf, &self.0.file)?;
            Ok(Photo::Own(Arc::new(texture)))
        };
        self.0.photo.get_or_init(make).clone()
    }
}
