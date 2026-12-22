use crate::{linear, png};
use std::fmt::Write;
use tree_mesh::{Mesh, Surface};

/// A plant as files whose names begin with `stem`: the Wavefront OBJ, its materials as MTL,
/// and a picture if it has cards. Corners carry their colours after their places, which most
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
    let mut materials = String::new();
    for surface in Surface::ALL {
        let (mut sum, mut count) = ([0_f32; 3], 0);
        for section in mesh.sections.iter().filter(|s| s.surface == surface) {
            if count == 0 {
                writeln!(out, "usemtl {}", surface.name()).expect(line);
            }
            for t in mesh.indices[section.range()].as_chunks::<3>().0 {
                // Counted from 1.
                let [a, b, c] = t.map(|i| i + 1);
                writeln!(out, "f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}").expect(line);
                let color = mesh.vertices[t[0] as usize].color;
                (0..3).for_each(|i| sum[i] += linear(f32::from(color[i]) / 255.));
                count += 1;
            }
        }
        if count == 0 {
            continue;
        }
        let [r, g, b] = sum.map(|s| s / count as f32);
        writeln!(
            materials,
            "newmtl {}\nKd {r:.4} {g:.4} {b:.4}",
            surface.name()
        )
        .expect(line);
        if surface == Surface::Card {
            writeln!(materials, "map_Kd {picture}\nmap_d -imfchan m {picture}").expect(line);
        }
        materials.push('\n');
    }
    let mut files = vec![
        (format!("{stem}.obj"), out.into_bytes()),
        (format!("{stem}.mtl"), materials.into_bytes()),
    ];
    if let Some(atlas) = &mesh.atlas {
        files.push((picture, png(atlas, &atlas.color)));
    }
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
                indices: 0..3,
            }],
            ..Mesh::default()
        };
        let files = obj(&mesh, "a\ncall evil.obj", "a\ncall b");
        let text = |i: usize| String::from_utf8(files[i].1.clone()).unwrap();
        assert!(text(0).lines().all(|l| !l.starts_with("call")));
        assert!(text(0).ends_with("usemtl Bark\nf 1/1/1 2/2/2 3/3/3\n"));
        assert!(text(1).contains("newmtl Bark"));
        assert_eq!((files.len(), files[0].0.as_str()), (2, "a call b.obj"));
    }
}
