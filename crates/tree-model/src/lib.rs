//! The document of Astra Tree.
//!
//! # Owns
//!
//! - [`Model`]: a hierarchy of [`Generator`]s, each with one parent and the settings that
//!   differ from their defaults.
//! - The table of [`properties`](properties::properties) of every [`Kind`]. The editor, the
//!   file format and the growing of a plant all read this one table.
//! - [`Material`](material::Material): a surface as nodes and wires.
//! - [`Curve`], and the file format, which is checked when it is read.
//!
//! # Does not own
//!
//! Anything that a model turns into. `tree-grow` makes the plant.
//!
//! ```
//! use tree_model::{Kind, Model};
//!
//! let mut model = Model::new("Oak");
//! let trunk = model.add(Kind::Branch, "Trunk", model.root()).unwrap();
//! model.generator_mut(trunk).unwrap().set_number("length", 9.0);
//! let read = Model::from_json(&model.to_json()).unwrap();
//! assert_eq!(read, model);
//! ```

mod curve;
pub mod examples;
mod form;
pub mod life;
mod limb;
pub mod material;
mod model;
mod picture;
pub mod presets;
pub mod properties;
mod stamp;
mod touch;

pub use curve::Curve;
pub use form::{Form, MAX_FORM, Shared};
pub use life::{Life, Season};
pub use limb::{Limb, MAX_LIMBS};
pub use model::{
    Generator, GeneratorId, Kind, MAX_GENERATORS, MAX_MATERIALS, Model, ModelError, Setting, Value,
};
pub use picture::{MAX_PICTURES, Picture};
pub use stamp::{MAX_STAMPS, Stamp};
pub use touch::{Effect, MAX_TOUCHES, Touch};
