//! How many triangles each generator of a saved model takes.
//!
//! `cargo run --release -p tree-mesh --example count FILE.astree`
use tree_grow::{Limits, grow};
use tree_mesh::{Quality, mesh};
use tree_model::Model;

fn main() {
    let file = std::env::args().nth(1).expect("a file");
    let text = std::fs::read_to_string(file).expect("a file that can be read");
    let model = Model::from_json(&text).expect("a model");
    let plant = grow(&model, Limits::default());
    for quality in Quality::ALL {
        let mesh = mesh(&model, &plant, quality);
        println!("{} {}", quality.name(), mesh.triangles());
        for s in &mesh.sections {
            let g = &model.generators()[s.generator as usize];
            println!("  {:16}{:9} {:?}", g.name, s.indices.len() / 3, s.surface);
        }
    }
}
