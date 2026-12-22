use crate::material::{lit, materials};
use crate::png;
use std::fmt::Write;
use tree_mesh::{Mesh, Surface};

/// A plant as files whose names begin with `stem`: the Wavefront OBJ, its materials as MTL,
/// and the pictures of its textures and cards. Corners carry their colours after their places, which most
/// programs read.
pub fn obj(mesh: &Mesh, name: &str, stem: &str) -> Vec<(String, Vec<u8>)> {
    // Names end at the end of a line, so a line break in one would be read as a command.
    let clean = |s: &str| s.replace(char::is_control, " ");
    let stem = clean(stem);
    let picture = format!("{stem}_cards.png");
    let mut out = String::with_capacity(mesh.vertices.len() * 110 + mesh.indices.len() * 12);
    let line = "writing to a string does not fail";
    writeln!(out, "# Astra Tree\nmtllib {stem}.mtl\no {}", clean(name)).expect(line);
    for v in &mesh.vertices {
        let ([x, y, z], [i, j, k], [s, t]) = (v.position, v.normal, v.uv);
        let light = f32::from(v.color[3]) / 255.;
        let [r, g, b] = [0, 1, 2].map(|i| f32::from(v.color[i]) / 255. * light);
        writeln!(
            out,
            "v {x} {y} {z} {r:.3} {g:.3} {b:.3}\nvn {i:.4} {j:.4} {k:.4}\nvt {s:.4} {t:.4}"
        )
        .expect(line);
    }
    let mut described = String::new();
    let mut pictures = Vec::new();
    // Not every program reads the colours of corners, so parts without a texture have a
    // material for each generator.
    let mut groups = Vec::new();
    for of in materials(&[mesh]) {
        let sections: Vec<_> = mesh.sections.iter().filter(|s| of.holds(s)).collect();
        if of.texture.is_some() || of.surface == Surface::Card {
            groups.push((of.name(), of, sections));
        } else {
            for section in sections {
                let name = format!("{}_{}", of.name(), section.generator);
                groups.push((name, of.clone(), vec![section]));
            }
        }
    }
    for (name, of, sections) in groups {
        let (mut sum, mut count) = ([0_f32; 3], 0);
        for section in sections {
            if count == 0 {
                writeln!(out, "usemtl {name}").expect(line);
            }
            for t in mesh.indices[section.range()].as_chunks::<3>().0 {
                // Counted from 1.
                let [a, b, c] = t.map(|i| i + 1);
                writeln!(out, "f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}").expect(line);
                let [r, g, b, _] = mesh.vertices[t[0] as usize].color;
                let color = lit([r, g, b, 255]);
                (0..3).for_each(|i| sum[i] += color[i] / of.most[i]);
                count += 1;
            }
        }
        if count == 0 {
            continue;
        }
        let [r, g, b] = sum.map(|s| (s / count as f32).min(1.));
        writeln!(described, "newmtl {name}\nKd {r:.4} {g:.4} {b:.4}").expect(line);
        let mut color = None;
        if let (Some(texture), Some((end, normals)), Some(pixels)) =
            (&of.texture, of.normals(), of.picture())
        {
            let file = format!("{stem}_{}", of.file);
            let normal = format!("{file}_normal.{end}");
            writeln!(described, "map_Bump -bm 1 {normal}").expect(line);
            let file = format!("{file}.png");
            pictures.push((file.clone(), png(texture.side() as u32, &pixels)));
            pictures.push((normal, normals.into_owned()));
            color = Some(file);
        } else if let (Surface::Card, Some(atlas)) = (of.surface, &mesh.atlas) {
            pictures.push((picture.clone(), png(atlas.size, &atlas.color)));
            color = Some(picture.clone());
        }
        if let Some(color) = color {
            writeln!(described, "map_Kd {color}").expect(line);
            if of.surface == Surface::Card {
                writeln!(described, "map_d -imfchan m {color}").expect(line);
            }
        }
        described.push('\n');
    }
    let mut files = vec![
        (format!("{stem}.obj"), out.into_bytes()),
        (format!("{stem}.mtl"), described.into_bytes()),
    ];
    files.extend(pictures);
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_mesh::{Section, Vertex};

    #[test]
    fn names_cannot_add_commands() {
        let mesh = Mesh {
            vertices: vec![Vertex::default(); 3],
            indices: vec![0, 1, 2],
            sections: vec![Section {
                generator: 1,
                surface: Surface::Bark,
                texture: None,
                indices: 0..3,
            }],
            ..Mesh::default()
        };
        let files = obj(&mesh, "a\ncall evil.obj", "a\ncall b");
        let text = |i: usize| String::from_utf8(files[i].1.clone()).unwrap();
        assert!(text(0).lines().all(|l| !l.starts_with("call")));
        assert!(text(0).ends_with("usemtl Bark_1\nf 1/1/1 2/2/2 3/3/3\n"));
        assert!(text(1).contains("newmtl Bark_1"));
        assert_eq!((files.len(), files[0].0.as_str()), (2, "a call b.obj"));
    }
}
