//! What the triangles of a plant are made of, in files.
use crate::{linear, png, stored};
use std::borrow::Cow;
use tree_mesh::{Mesh, Section, Surface};
use tree_texture::Photo;

/// A surface, with a texture or without one.
#[derive(Clone)]
pub struct Material {
    pub surface: Surface,
    pub texture: Option<Photo>,
    /// The name of the texture in files, which no other one has.
    pub file: String,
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
                let texture = section.texture.clone();
                // Without spaces, which not every program can read.
                let name = texture.as_ref().map(|t| t.name.replace(' ', "_"));
                let name = name.unwrap_or_default();
                let taken = |file: &String| {
                    let mut others = out.iter().filter(|m| m.texture != texture);
                    !file.is_empty() && others.any(|m| m.file.eq_ignore_ascii_case(file))
                };
                let more = (2..).map(|i| format!("{name}_{i}"));
                let mut names = std::iter::once(name.clone()).chain(more);
                let file = names.find(|n| !taken(n)).unwrap_or_default();
                let most = if texture.is_some() {
                    [0.02; 3]
                } else {
                    [1.; 3]
                };
                out.push(Material {
                    surface,
                    texture,
                    file,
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
        self.surface == section.surface && self.texture == section.texture
    }
    pub fn name(&self) -> String {
        match self.texture {
            Some(_) => format!("{}_{}", self.surface.name(), self.file),
            None => self.surface.name().to_string(),
        }
    }
    /// The end of the name of its normals, and their file.
    pub fn normals(&self) -> Option<(&'static str, Cow<'static, [u8]>)> {
        let texture = self.texture.as_ref()?;
        Some(match texture.normal_file() {
            Some(file) => ("jpg", file.into()),
            None => {
                let size = texture.side() as u32;
                ("png", png(size, &texture.normal_pixels()).into())
            }
        })
    }
    /// The light that gets to a place, the roughness and the metal in it, in red, green and blue.
    pub fn surfaces(&self) -> Option<Vec<u8>> {
        let texture = self.texture.as_ref()?;
        let mut pixels = texture.surface_pixels()?;
        pixels.iter_mut().for_each(|p| p[3] = 255);
        Some(png(texture.side() as u32, &pixels))
    }
    /// The colours of its texture for a file.
    pub fn picture(&self) -> Option<Vec<[u8; 4]>> {
        let texture = self.texture.as_ref()?;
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
                texture: Some(Photo::Bundled(texture)),
                file: String::new(),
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

    /// Two pictures from files with one name must not take each other's place.
    #[test]
    fn own_pictures_keep_apart() {
        use tree_grow::{Limits, grow};
        use tree_mesh::{Quality, mesh};
        use tree_model::{Kind, Model, Picture};
        let file = |c: u8| png(4, &[[c, c / 2, c / 3, 255]; 16]);
        let mut m = Model::new("");
        let trunk = m.add(Kind::Branch, "", m.root()).unwrap();
        let bough = m.add(Kind::Branch, "", trunk).unwrap();
        for (id, c) in [(trunk, 200), (bough, 90)] {
            let g = m.generator_mut(id).unwrap();
            g.picture = Some(Picture::read("Bark.png", false, &file(c)).unwrap());
            g.set_choice("texture", "own");
        }
        let text = m.to_json();
        let read = Model::from_json(&text).unwrap();
        assert_eq!(read, m);
        let plant = grow(&read, Limits::default());
        let mesh = mesh(&read, &plant, Quality::Low);
        let names: Vec<_> = materials(&[&mesh, &mesh])
            .iter()
            .map(Material::name)
            .collect();
        assert_eq!(names, ["Bark_Bark", "Bark_Bark_2"]);
        let files: Vec<_> = crate::obj(&mesh, "", "x")
            .into_iter()
            .map(|f| f.0)
            .collect();
        assert!(files.contains(&"x_Bark.png".to_string()));
        assert!(files.contains(&"x_Bark_2_normal.png".to_string()));
        // A leaf's picture on bark, and one that is broken.
        let leaf = text.replacen(
            "\"name\": \"Bark.png\"",
            "\"name\": \"\", \"leaf\": true",
            1,
        );
        assert!(leaf != text && Model::from_json(&leaf).is_err());
        let broken = text.replacen("\"png\": \"iVBO", "\"png\": \"iVBA", 1);
        assert!(broken != text && Model::from_json(&broken).is_err());
    }
}
