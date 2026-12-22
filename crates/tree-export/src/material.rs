//! What the triangles of a plant are made of, in files.
use crate::{linear, stored};
use tree_mesh::{Mesh, Section, Surface};
use tree_texture::Texture;

/// A surface, with a bundled texture or without one.
#[derive(Clone)]
pub struct Material {
    pub surface: Surface,
    pub texture: Option<&'static Texture>,
    /// The brightest colour of its corners, in light. The picture has it in the file, as
    /// nothing in a file may be brighter than white: corners × this × the bundled picture.
    pub most: [f32; 3],
}

/// The materials of all meshes, in the order of the surfaces.
pub fn materials(meshes: &[&Mesh]) -> Vec<Material> {
    let mut out: Vec<Material> = Vec::new();
    for surface in Surface::ALL {
        let sections = meshes
            .iter()
            .flat_map(|m| m.sections.iter().map(move |s| (*m, s)))
            .filter(|(_, s)| s.surface == surface && !s.indices.is_empty());
        for (mesh, section) in sections {
            let at = out.iter().position(|m| m.holds(section));
            let at = at.unwrap_or_else(|| {
                let texture = tree_texture::find(section.texture);
                let most = if texture.is_some() {
                    [0.02; 3]
                } else {
                    [1.; 3]
                };
                out.push(Material {
                    surface,
                    texture,
                    most,
                });
                out.len() - 1
            });
            if out[at].texture.is_some() {
                for i in &mesh.indices[section.range()] {
                    let color = lit(mesh.vertices[*i as usize].color);
                    (0..3).for_each(|c| out[at].most[c] = out[at].most[c].max(color[c]));
                }
            }
        }
    }
    out
}

/// The colour of a corner, in light.
pub fn lit([r, g, b, light]: [u8; 4]) -> [f32; 3] {
    let light = f32::from(light) / 255.;
    [r, g, b].map(|c| linear(f32::from(c) / 255. * light))
}

impl Material {
    pub fn holds(&self, section: &Section) -> bool {
        self.surface == section.surface && self.texture.map_or("", |t| t.name) == section.texture
    }
    /// Without spaces, which not every program can read.
    pub fn name(&self) -> String {
        match self.texture {
            Some(t) => format!("{}_{}", self.surface.name(), t.name.replace(' ', "_")),
            None => self.surface.name().to_string(),
        }
    }
    /// The colours of its texture for a file.
    pub fn picture(&self) -> Option<Vec<[u8; 4]>> {
        let texture = self.texture?;
        let table = self.most.map(|most| {
            let byte = |v: usize| linear(v as f32 / 255.) * most / texture.level;
            let table: Vec<u8> = (0..256)
                .map(|v| (stored(byte(v).min(1.)) * 255.).round() as u8)
                .collect();
            table
        });
        let mut pixels = texture.color_pixels();
        for p in &mut pixels {
            (0..3).for_each(|c| p[c] = table[c][usize::from(p[c])]);
        }
        Some(pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A corner in the colour of the photo gives the photo back.
    #[test]
    fn pictures_have_the_colour_of_their_photo() {
        for texture in &tree_texture::ALL {
            let [r, g, b] = texture.mean;
            let most = lit([r, g, b, 255]);
            let of = Material {
                surface: Surface::Bark,
                texture: Some(texture),
                most,
            };
            let (mut sum, mut full) = ([0_f64; 3], 0_f64);
            for p in of.picture().unwrap() {
                let weight = f64::from(p[3]) / 255.;
                full += weight;
                (0..3).for_each(|c| {
                    sum[c] += f64::from(linear(f32::from(p[c]) / 255.)) * weight;
                });
            }
            for c in 0..3 {
                let (is, should) = (stored((sum[c] / full) as f32), stored(most[c]));
                assert!(
                    (is - should).abs() < 0.03,
                    "{}: {is} {should}",
                    texture.name
                );
            }
        }
    }
}
