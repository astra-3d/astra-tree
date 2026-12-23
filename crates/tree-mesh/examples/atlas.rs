//! Writes the pictures of an example's cards as a PPM file: `atlas NAME FILE`.
use std::io::Write;
use tree_grow::{Limits, grow};
use tree_mesh::{Quality, mesh};
use tree_model::examples::EXAMPLES;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [name, file] = &args[..] else {
        eprintln!("atlas NAME FILE");
        return Ok(());
    };
    let Some(example) = EXAMPLES.iter().find(|e| e.name == name) else {
        eprintln!("there is no example with this name");
        return Ok(());
    };
    let model = (example.model)();
    let mesh = mesh(&model, &grow(&model, Limits::default()), Quality::High);
    let Some(atlas) = mesh.atlas else {
        eprintln!("it has no cards");
        return Ok(());
    };
    let mut out = std::io::BufWriter::new(std::fs::File::create(file)?);
    writeln!(out, "P6 {0} {0} 255", atlas.size)?;
    for p in &atlas.color {
        // What is not covered is black.
        let seen = if p[3] > 102 {
            [p[0], p[1], p[2]]
        } else {
            [0; 3]
        };
        out.write_all(&seen)?;
    }
    out.flush()
}
