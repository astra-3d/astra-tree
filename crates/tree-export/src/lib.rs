//! Writes plants as files that engines and modelling programs read.
//!
//! # Owns
//!
//! - glTF 2.0 in one binary file ([`glb`]), the format to prefer. It can hold a plant at
//!   several qualities, for a game to choose from by distance.
//! - Wavefront OBJ ([`obj`]), for programs that read nothing else.
//!
//! # Does not own
//!
//! Files: these functions give bytes, and the caller decides where they go.
//!
//! # Wind
//!
//! glTF has no place for wind, so it travels as texture coordinates. `TEXCOORD_1` holds how
//! far a corner moves with the whole plant and with its branch, `TEXCOORD_2` how far it
//! trembles by itself and when its branch swings. The first three are metres at full wind,
//! the last is a share of a turn from 0 to 1.

mod gltf;
mod wavefront;

pub use gltf::glb;
pub use wavefront::obj;

use tree_mesh::Atlas;

/// Pictures as PNG, with rows from the top.
fn png(atlas: &Atlas, pixels: &[[u8; 4]]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, atlas.size, atlas.size);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let line = "writing to memory does not fail";
    let mut writer = encoder.write_header().expect(line);
    writer.write_image_data(pixels.as_flattened()).expect(line);
    writer.finish().expect(line);
    out
}

/// Light from a colour in sRGB, both from 0 to 1.
fn linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
