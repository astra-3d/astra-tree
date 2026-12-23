//! Writes plants as files that engines and modelling programs read.
//!
//! # Owns
//!
//! - glTF 2.0 in one binary file ([`glb`]), the format to prefer. It can hold a plant at
//!   several qualities, for a game to choose from by distance.
//! - Wavefront OBJ ([`obj`]), for programs that read nothing else.
//! - What Godot, Unity and Unreal Engine need besides ([`Engine`]): shaders and importers.
//!
//! # Does not own
//!
//! Files: these functions give bytes, and the caller decides where they go.
//!
//! # Textures
//!
//! Files hold the bundled textures that a plant uses, already in its colours.
//!
//! # Wind
//!
//! glTF has no place for wind, so it travels as texture coordinates. `TEXCOORD_1` holds how
//! far a corner moves with the whole plant and with its branch, `TEXCOORD_2` how far it
//! trembles by itself and when its branch swings. The first three are metres at full wind,
//! the last is a share of a turn from 0 to 1.

mod engine;
mod gltf;
mod material;
mod wavefront;

pub use engine::Engine;
pub use gltf::glb;
pub use wavefront::obj;

/// Pictures as PNG, with rows from the top.
fn png(wide: u32, pixels: &[[u8; 4]]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, wide, pixels.len() as u32 / wide);
    let clear = pixels.iter().any(|p| p[3] < 255);
    let solid: Vec<u8> = if clear {
        encoder.set_color(png::ColorType::Rgba);
        Vec::new()
    } else {
        encoder.set_color(png::ColorType::Rgb);
        pixels.iter().flat_map(|p| [p[0], p[1], p[2]]).collect()
    };
    encoder.set_depth(png::BitDepth::Eight);
    let line = "writing to memory does not fail";
    let mut writer = encoder.write_header().expect(line);
    let data = if clear { pixels.as_flattened() } else { &solid };
    writer.write_image_data(data).expect(line);
    writer.finish().expect(line);
    out
}

/// The other way around than [`linear`].
fn stored(v: f32) -> f32 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1. / 2.4) - 0.055
    }
}

/// Light from a colour in sRGB, both from 0 to 1.
fn linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
